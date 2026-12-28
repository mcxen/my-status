use worker::Result;

use super::Store;

impl Store {
    pub async fn add_session(&self, hash: &str, expires: i64, now: i64) -> Result<()> {
        self.0
            .batch(vec![
                self.0.prepare("DELETE FROM session WHERE expires <= ?").bind(&[(now as f64).into()])?,
                self.0
                    .prepare("INSERT INTO session (hash, expires) VALUES (?, ?)")
                    .bind(&[hash.into(), (expires as f64).into()])?,
            ])
            .await?;
        Ok(())
    }

    pub async fn is_session(&self, hash: &str, now: i64) -> Result<bool> {
        let expires: Option<i64> = self
            .0
            .prepare("SELECT expires FROM session WHERE hash = ? AND expires > ?")
            .bind(&[hash.into(), (now as f64).into()])?
            .first(Some("expires"))
            .await?;
        Ok(expires.is_some())
    }

    pub async fn end_session(&self, hash: &str) -> Result<()> {
        self.0.prepare("DELETE FROM session WHERE hash = ?").bind(&[hash.into()])?.run().await?;
        Ok(())
    }
}
