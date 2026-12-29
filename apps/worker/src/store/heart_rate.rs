use protocol::HeartRate;
use worker::Result;

use super::{Store, json};

impl Store {
    pub async fn heart_rate(&self) -> Result<HeartRate> {
        let spans = self.0.prepare("SELECT * FROM heart_rate ORDER BY start").all().await?.results()?;
        Ok(HeartRate { spans })
    }

    pub async fn replace_heart_rate(&self, day: &HeartRate) -> Result<()> {
        self.0
            .batch(vec![
                self.0.prepare("DELETE FROM heart_rate"),
                self.0
                    .prepare(
                        "INSERT INTO heart_rate (start, average, minimum, maximum)
                         SELECT value ->> 'start', value ->> 'average', value ->> 'minimum', value ->> 'maximum'
                         FROM json_each(?)",
                    )
                    .bind(&[json(&day.spans)?])?,
            ])
            .await?;
        Ok(())
    }
}
