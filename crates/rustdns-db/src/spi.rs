//! Neutral extension receipts. A callback can only advance the binding cursor
//! and enqueue a review item. No record, user or financial mutations occur here.
use crate::{MySqlRepo, billing::actor, db};
use rustdns_adapters::spi::{Channel, VerifiedEvent, valid_id};
use rustdns_core::{AppError, AppResult, AuthContext, models::DnsRecordItem};
use sqlx::MySqlConnection;

fn conflict() -> AppError {
    AppError::Conflict("扩展事件与当前资源不一致".into())
}

async fn check_resource(
    conn: &mut MySqlConnection,
    tenant: i64,
    resource: &str,
    revision: u64,
) -> AppResult<()> {
    let found: Option<String> = sqlx::query_scalar(
        "SELECT record_no FROM dnsr1_dns_record
        WHERE record_no=? AND tenant_id=? AND record_version=? AND del_flag='0'
        AND pending_delete_task_id IS NULL LOCK IN SHARE MODE",
    )
    .bind(resource)
    .bind(tenant)
    .bind(revision)
    .fetch_optional(conn)
    .await
    .map_err(db)?;
    if found.as_deref() == Some(resource) {
        Ok(())
    } else {
        Err(conflict())
    }
}

impl MySqlRepo {
    pub async fn bind_extension(
        &self,
        auth: &AuthContext,
        channel: Channel,
        provider: &'static str,
        record: &DnsRecordItem,
        external: &str,
    ) -> AppResult<()> {
        if !auth.can_access_tenant(record.tenant_id)
            || !valid_id(&record.record_no)
            || !valid_id(provider)
            || !valid_id(external)
            || record.record_version == 0
        {
            return Err(conflict());
        }
        let mut tx = self.pool.begin().await.map_err(db)?;
        actor(&mut tx, auth).await?;
        check_resource(
            &mut tx,
            record.tenant_id,
            &record.record_no,
            record.record_version,
        )
        .await?;
        let name = channel.name().as_bytes();
        let code = provider.as_bytes();
        let previous: Option<(i64, u64, Vec<u8>)> = sqlx::query_as(
            "SELECT id,revision,external_id FROM rustdns_extension_binding
             WHERE channel=? AND provider_code=? AND tenant_id=? AND resource_ref=? FOR UPDATE",
        )
        .bind(name)
        .bind(code)
        .bind(record.tenant_id)
        .bind(record.record_no.as_bytes())
        .fetch_optional(&mut *tx)
        .await
        .map_err(db)?;
        match previous {
            Some((_, rev, id)) if rev == record.record_version && id == external.as_bytes() => (),
            Some((id, rev, _)) if rev < record.record_version => {
                sqlx::query(
                    "UPDATE rustdns_extension_binding SET external_id=?,revision=?,
                    last_sequence=0,terminal=0 WHERE id=?",
                )
                .bind(external.as_bytes())
                .bind(record.record_version)
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db)?;
            }
            Some(_) => return Err(conflict()),
            None => {
                sqlx::query("INSERT INTO rustdns_extension_binding
                    (channel,provider_code,tenant_id,resource_ref,external_id,revision) VALUES(?,?,?,?,?,?)")
                    .bind(name).bind(code).bind(record.tenant_id).bind(record.record_no.as_bytes())
                    .bind(external.as_bytes()).bind(record.record_version)
                    .execute(&mut *tx).await.map_err(db)?;
            }
        }
        tx.commit().await.map_err(db)
    }

    pub async fn queue_extension_event(&self, verified: &VerifiedEvent) -> AppResult<()> {
        let e = verified.event();
        let name = verified.channel().name().as_bytes();
        let code = verified.provider().as_bytes();
        let mut tx = self.pool.begin().await.map_err(db)?;
        // Serialize against record edits, provider rebindings and other callbacks.
        // An already committed identical event can still be acknowledged after an edit.
        let current = check_resource(&mut tx, e.tenant_id, &e.resource_ref, e.revision).await;
        let binding: Option<(i64, u64, bool)> = sqlx::query_as(
            "SELECT id,last_sequence,terminal
            FROM rustdns_extension_binding WHERE channel=? AND provider_code=? AND tenant_id=?
            AND external_id=? AND resource_ref=? AND revision=? FOR UPDATE",
        )
        .bind(name)
        .bind(code)
        .bind(e.tenant_id)
        .bind(e.external_id.as_bytes())
        .bind(e.resource_ref.as_bytes())
        .bind(e.revision)
        .fetch_optional(&mut *tx)
        .await
        .map_err(db)?;
        let prior: Option<Vec<u8>> = sqlx::query_scalar(
            "SELECT body_sha256 FROM rustdns_extension_inbox
            WHERE channel=? AND provider_code=? AND tenant_id=? AND event_id=? LOCK IN SHARE MODE",
        )
        .bind(name)
        .bind(code)
        .bind(e.tenant_id)
        .bind(e.event_id.as_bytes())
        .fetch_optional(&mut *tx)
        .await
        .map_err(db)?;
        if let Some(digest) = prior {
            if digest != verified.digest().as_slice() {
                return Err(conflict());
            }
            return tx.commit().await.map_err(db);
        }
        current?;
        let (id, sequence, terminal) = binding.ok_or_else(conflict)?;
        if terminal || e.sequence <= sequence {
            return Err(conflict());
        }
        sqlx::query(
            "INSERT INTO rustdns_extension_inbox
            (channel,provider_code,tenant_id,resource_ref,external_id,event_id,nonce,revision,
            sequence_no,body_sha256,provider_status) VALUES(?,?,?,?,?,?,?,?,?,?,?)",
        )
        .bind(name)
        .bind(code)
        .bind(e.tenant_id)
        .bind(e.resource_ref.as_bytes())
        .bind(e.external_id.as_bytes())
        .bind(e.event_id.as_bytes())
        .bind(verified.nonce().as_bytes())
        .bind(e.revision)
        .bind(e.sequence)
        .bind(verified.digest().as_slice())
        .bind(&e.status)
        .execute(&mut *tx)
        .await
        .map_err(db)?;
        let n = sqlx::query(
            "UPDATE rustdns_extension_binding SET last_sequence=?,terminal=?
            WHERE id=? AND last_sequence=? AND terminal=0",
        )
        .bind(e.sequence)
        .bind(e.status == "completed")
        .bind(id)
        .bind(sequence)
        .execute(&mut *tx)
        .await
        .map_err(db)?
        .rows_affected();
        if n != 1 {
            return Err(conflict());
        }
        tx.commit().await.map_err(db)
    }
}
