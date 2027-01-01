//! Bounded SMTP submission over implicit TLS or mandatory STARTTLS.
//! Never expose server replies or message content in errors.
use base64::{Engine as _, engine::general_purpose::STANDARD as B64};
use rustdns_core::{AppError, AppResult};
use std::{io, net::SocketAddr, sync::Arc, time::Duration};
use tokio::{
    io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader},
    net::TcpStream,
    time::timeout,
};
use tokio_rustls::{
    TlsConnector,
    rustls::{ClientConfig, RootCertStore, pki_types::ServerName},
};

pub struct Smtp<'a> {
    pub host: &'a str,
    pub addr: SocketAddr,
    pub ssl: bool,
    pub username: &'a str,
    pub password: &'a str,
    pub sender: &'a str,
    pub loopback_fixture: bool,
}

pub struct Message<'a> {
    pub recipient: &'a str,
    pub subject: &'a str,
    pub text: &'a str,
    pub id: &'a str,
}

fn unavailable() -> AppError {
    AppError::ServiceUnavailable("邮件服务器不可用或拒绝投递".into())
}
fn invalid() -> io::Error {
    io::Error::from(io::ErrorKind::InvalidData)
}
fn address(s: &str) -> bool {
    s.len() <= 254
        && s.split_once('@')
            .is_some_and(|(l, r)| !l.is_empty() && !r.is_empty() && !r.contains('@'))
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-+@".contains(&c))
}

async fn reply<T: AsyncRead + AsyncWrite + Unpin>(
    io: &mut BufReader<T>,
    codes: &[u16],
) -> io::Result<String> {
    let mut out = String::new();
    for _ in 0..48 {
        let mut line = Vec::new();
        (&mut *io).take(1024).read_until(b'\n', &mut line).await?;
        if line.len() < 5 || !line.ends_with(b"\r\n") || !line[..3].iter().all(u8::is_ascii_digit) {
            return Err(invalid());
        }
        let n = (line[0] - 48) as u16 * 100 + (line[1] - 48) as u16 * 10 + (line[2] - 48) as u16;
        if !codes.contains(&n) {
            return Err(invalid());
        }
        out.push_str(&String::from_utf8_lossy(&line[4..]).to_ascii_uppercase());
        match line[3] {
            b' ' | b'\r' => return Ok(out),
            b'-' => (),
            _ => return Err(invalid()),
        }
    }
    Err(invalid())
}

async fn command<T: AsyncRead + AsyncWrite + Unpin>(
    io: &mut BufReader<T>,
    cmd: &str,
    codes: &[u16],
) -> io::Result<String> {
    io.write_all(cmd.as_bytes()).await?;
    io.write_all(b"\r\n").await?;
    io.flush().await?;
    reply(io, codes).await
}

async fn submit<T: AsyncRead + AsyncWrite + Unpin>(
    mut io: BufReader<T>,
    cfg: &Smtp<'_>,
    msg: Option<Message<'_>>,
    greeting: bool,
) -> io::Result<()> {
    if greeting {
        reply(&mut io, &[220]).await?;
    }
    let caps = command(&mut io, "EHLO rustdns.local", &[250]).await?;
    if !cfg.password.is_empty() {
        let has = |method: &str| {
            caps.lines().any(|line| {
                line.starts_with("AUTH ") && line.split_ascii_whitespace().any(|s| s == method)
            })
        };
        if has("PLAIN") {
            let auth = B64.encode(format!("\0{}\0{}", cfg.username, cfg.password));
            command(&mut io, &format!("AUTH PLAIN {auth}"), &[235]).await?;
        } else if has("LOGIN") {
            command(&mut io, "AUTH LOGIN", &[334]).await?;
            command(&mut io, &B64.encode(cfg.username), &[334]).await?;
            command(&mut io, &B64.encode(cfg.password), &[235]).await?;
        } else {
            return Err(invalid());
        }
    }
    if let Some(m) = msg {
        if !address(m.recipient)
            || m.id.is_empty()
            || !m.id.bytes().all(|v| v.is_ascii_alphanumeric() || v == b'-')
        {
            return Err(invalid());
        }
        command(&mut io, &format!("MAIL FROM:<{}>", cfg.username), &[250]).await?;
        command(&mut io, &format!("RCPT TO:<{}>", m.recipient), &[250, 251]).await?;
        command(&mut io, "DATA", &[354]).await?;
        let domain = cfg.username.split_once('@').ok_or_else(invalid)?.1;
        let mut raw = format!(
            "Date: {}\r\nMessage-ID: <{}@{}>\r\nFrom: =?UTF-8?B?{}?= <{}>\r\nTo: <{}>\r\nSubject: =?UTF-8?B?{}?=\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=UTF-8\r\nContent-Transfer-Encoding: base64\r\n\r\n",
            chrono::Utc::now().to_rfc2822(),
            m.id,
            domain,
            B64.encode(cfg.sender),
            cfg.username,
            m.recipient,
            B64.encode(m.subject)
        );
        for chunk in B64.encode(m.text).as_bytes().chunks(76) {
            raw.push_str(std::str::from_utf8(chunk).map_err(|_| invalid())?);
            raw.push_str("\r\n");
        }
        raw.push('.');
        command(&mut io, &raw, &[250]).await?;
    }
    // A lost QUIT reply must not convert an accepted message into a retry.
    let _ = io.write_all(b"QUIT\r\n").await;
    Ok(())
}

pub async fn deliver(cfg: Smtp<'_>, msg: Option<Message<'_>>) -> AppResult<()> {
    if !address(cfg.username) || cfg.sender.len() > 128 || cfg.password.contains('\0') {
        return Err(unavailable());
    }
    let stream = timeout(Duration::from_secs(8), TcpStream::connect(cfg.addr))
        .await
        .map_err(|_| unavailable())?
        .map_err(|_| unavailable())?;
    timeout(Duration::from_secs(30), async {
        if cfg.loopback_fixture
            && cfg.addr.ip().is_loopback()
            && cfg.host.parse::<std::net::IpAddr>().ok() == Some(cfg.addr.ip())
        {
            return submit(BufReader::new(stream), &cfg, msg, true).await;
        }
        let stream = if cfg.ssl {
            stream
        } else {
            let mut plain = BufReader::new(stream);
            reply(&mut plain, &[220]).await?;
            let caps = command(&mut plain, "EHLO rustdns.local", &[250]).await?;
            if !caps.lines().any(|s| s.trim() == "STARTTLS") {
                return Err(invalid());
            }
            command(&mut plain, "STARTTLS", &[220]).await?;
            if !plain.buffer().is_empty() {
                return Err(invalid());
            }
            plain.into_inner()
        };
        let name = ServerName::try_from(cfg.host.to_owned()).map_err(|_| invalid())?;
        let roots = RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        // Keep the workspace ring provider explicit until its TLS stack supports PQ.
        #[allow(deprecated)]
        let config = ClientConfig::builder_with_provider(Arc::new(
            tokio_rustls::rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .map_err(|_| invalid())?
        .with_root_certificates(roots)
        .with_no_client_auth();
        let tls = TlsConnector::from(Arc::new(config))
            .connect(name, stream)
            .await?;
        submit(BufReader::new(tls), &cfg, msg, cfg.ssl).await
    })
    .await
    .map_err(|_| unavailable())?
    .map_err(|_| unavailable())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn malformed_smtp_reply_is_rejected() {
        let (mut a, b) = tokio::io::duplex(128);
        a.write_all(b"250-test\r\n530 invalid\r\n").await.unwrap();
        assert!(reply(&mut BufReader::new(b), &[250]).await.is_err());
        assert!(!address("a@b\r\nRCPT TO:<x@b>"));
    }
}
