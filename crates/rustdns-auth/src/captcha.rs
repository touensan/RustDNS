use crate::font::FONT;
use crate::AuthService;
use base64::{Engine, engine::general_purpose::STANDARD};
use chrono::{Duration, Utc};
use hmac::{Hmac, Mac};
use image::{Rgb, RgbImage, codecs::jpeg::JpegEncoder};
use rand::Rng;
use subtle::ConstantTimeEq;
use rustdns_core::{AppError, AppResult};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn render() -> AppResult<(String, String)> {
    let mut rng = rand::thread_rng();
    let mut img = RgbImage::from_pixel(120, 40, Rgb([247,249,252]));
    for _ in 0..3 {
        let (a,b): (u32,u32) = (rng.gen_range(0..40), rng.gen_range(0..40));
        for x in 0..120 {
            img.put_pixel(x, (a*(120-x)+b*x)/120, Rgb([143,171,202]));
        }
    }
    let mut answer = String::new();
    for i in 0..4 {
        let (ch, rows) = FONT[rng.gen_range(0..FONT.len())];
        answer.push(ch);
        let y0: u32 = rng.gen_range(3..=9);
        let ink = Rgb([rng.gen_range(10..70),42,rng.gen_range(70..130)]);
        for y in 0..28 {
            for x in 0..20 {
                if rows[(y/4) as usize] & (16 >> (x/4)) != 0 {
                    img.put_pixel(i*30+5+x, y0+y, ink);
                }
            }
        }
    }
    for _ in 0..130 {
        img.put_pixel(rng.gen_range(0..120), rng.gen_range(0..40), Rgb([113,151,192]));
    }
    let mut buf = Vec::new();
    JpegEncoder::new_with_quality(&mut buf, 88).encode_image(&img)
        .map_err(|e| AppError::Internal(e.to_string()))?;
    Ok((answer, STANDARD.encode(buf)))
}

fn scope() -> [u8;32] {
    Sha256::digest(b"captcha:login").into()
}

impl AuthService {
    fn mac(&self, challenge: &[u8;16], code: &str) -> [u8;32] {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.secret.as_bytes())
            .expect("HMAC supports arbitrary key lengths");
        mac.update(challenge);
        mac.update(code.to_ascii_lowercase().as_bytes());
        mac.finalize().into_bytes().into()
    }

    pub async fn generate_captcha(&self, scene: &str) -> AppResult<Value> {
        let enabled = self.flag("sys.account.captchaEnabled", true).await? || scene == "reward";
        let mut result = json!({
            "captchaEnabled":enabled, "registerEnabled":self.flag("sys.account.registerUser", false).await?,
            "registerEmailCodeEnabled":false, "mailAllowedEmailSuffixes":"", "mailEmailSuffixTip":"",
            "maintenance":{"enabled":false}
        });
        if enabled {
            let challenge = rand::random::<[u8;16]>();
            let (answer, img) = render()?;
            self.captchas.store_captcha(challenge, scope(), self.mac(&challenge, &answer),
                Utc::now()+Duration::minutes(2)).await?;
            result["uuid"] = json!(hex::encode(challenge));
            result["img"] = json!(img);
        }
        Ok(result)
    }

    pub(crate) async fn check_code(&self, uuid: &str, code: &str) -> AppResult<()> {
        if !self.flag("sys.account.captchaEnabled", true).await? {
            return Ok(());
        }
        let mut challenge = [0;16];
        if hex::decode_to_slice(uuid, &mut challenge).is_ok()
            && let Some(stored) = self.captchas.take_captcha(&challenge, &scope()).await?
            && code.len() == 4 && bool::from(stored.ct_eq(&self.mac(&challenge, code))) {
            return Ok(());
        }
        Err(AppError::BadRequest("验证码错误或已失效".into()))
    }
}
