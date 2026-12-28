use serde::Deserialize;
use worker::{Error, Result};

use super::Store;

#[derive(Deserialize)]
pub struct Tokens {
    pub access_token: String,
    pub refresh_token: String,
    pub token_expires: i64,
    pub synced_at: Option<i64>,
    pub webhook_id: Option<String>,
}

impl Store {
    pub async fn new_monzo_state(&self, expires: i64) -> Result<String> {
        self.0
            .prepare(
                "INSERT INTO monzo_sign_in (id, state, expires) VALUES (1, lower(hex(randomblob(24))), ?)
                 ON CONFLICT (id) DO UPDATE SET state = excluded.state, expires = excluded.expires
                 RETURNING state",
            )
            .bind(&[(expires as f64).into()])?
            .first(Some("state"))
            .await?
            .ok_or_else(|| Error::RustError("no state".into()))
    }

    pub async fn take_monzo_state(&self, state: &str, now: i64) -> Result<bool> {
        let spent: Option<i64> = self
            .0
            .prepare("DELETE FROM monzo_sign_in WHERE state = ? AND expires > ? RETURNING id")
            .bind(&[state.into(), (now as f64).into()])?
            .first(Some("id"))
            .await?;
        Ok(spent.is_some())
    }

    pub async fn tokens(&self) -> Result<Option<Tokens>> {
        self.0
            .prepare("SELECT access_token, refresh_token, token_expires, synced_at, webhook_id FROM monzo")
            .first(None)
            .await
    }

    pub async fn save_tokens(&self, access: &str, refresh: &str, expires: i64) -> Result<()> {
        self.0
            .prepare(
                "INSERT INTO monzo (id, access_token, refresh_token, token_expires) VALUES (1, ?, ?, ?)
                 ON CONFLICT (id) DO UPDATE SET access_token = excluded.access_token,
                 refresh_token = excluded.refresh_token, token_expires = excluded.token_expires",
            )
            .bind(&[access.into(), refresh.into(), (expires as f64).into()])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn expire_token(&self) -> Result<()> {
        self.0.prepare("UPDATE monzo SET token_expires = 0").run().await?;
        Ok(())
    }

    pub async fn set_approved(&self, approved: bool) -> Result<()> {
        self.0
            .prepare("UPDATE monzo SET approved = ?")
            .bind(&[f64::from(u8::from(approved)).into()])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn set_synced(&self, at: i64) -> Result<()> {
        self.0
            .prepare("UPDATE monzo SET approved = 1, synced_at = ?")
            .bind(&[(at as f64).into()])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn set_webhook(&self, id: &str, key_hash: &str) -> Result<()> {
        self.0
            .prepare("UPDATE monzo SET webhook_id = ?, webhook_key_hash = ?")
            .bind(&[id.into(), key_hash.into()])?
            .run()
            .await?;
        Ok(())
    }

    pub async fn is_webhook(&self, key_hash: &str) -> Result<bool> {
        let id: Option<String> = self
            .0
            .prepare("SELECT webhook_id FROM monzo WHERE webhook_key_hash = ?")
            .bind(&[key_hash.into()])?
            .first(Some("webhook_id"))
            .await?;
        Ok(id.is_some())
    }

    pub async fn forget_monzo(&self) -> Result<()> {
        self.0.prepare("DELETE FROM monzo").run().await?;
        Ok(())
    }
}
