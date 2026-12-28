use std::collections::BTreeSet;

use protocol::{Admin, Monzo, Place, Section};
use serde::Deserialize;
use worker::{Error, Result};

use super::{HIDDEN, Store, name, sections};

pub struct Settings {
    pub hidden: BTreeSet<Section>,
    pub place: Option<Place>,
}

#[derive(Deserialize)]
struct MonzoRow {
    approved: u8,
}

impl Store {
    pub async fn settings(&self) -> Result<Settings> {
        let results = self
            .0
            .batch(vec![self.0.prepare(HIDDEN), self.0.prepare("SELECT latitude, longitude FROM place")])
            .await?;
        let [hidden, place] = &results[..] else {
            return Err(Error::RustError("D1 answered with another number of results".into()));
        };
        Ok(Settings { hidden: sections(hidden.results()?), place: place.results()?.pop() })
    }

    pub async fn hidden(&self) -> Result<BTreeSet<Section>> {
        Ok(sections(self.0.prepare(HIDDEN).all().await?.results()?))
    }

    pub async fn admin(&self) -> Result<Admin> {
        let results =
            self.0.batch(vec![self.0.prepare(HIDDEN), self.0.prepare("SELECT approved FROM monzo")]).await?;
        let [hidden, monzo] = &results[..] else {
            return Err(Error::RustError("D1 answered with another number of results".into()));
        };
        let monzo = match monzo.results::<MonzoRow>()?.pop() {
            Some(row) if row.approved == 1 => Monzo::Connected,
            Some(_) => Monzo::Unapproved,
            None => Monzo::Disconnected,
        };
        Ok(Admin { hidden: sections(hidden.results()?), monzo })
    }

    pub async fn set_hidden(&self, sections: &BTreeSet<Section>) -> Result<()> {
        let mut statements = vec![self.0.prepare("DELETE FROM hidden")];
        for section in sections {
            statements.push(
                self.0
                    .prepare("INSERT OR IGNORE INTO hidden (section) VALUES (?)")
                    .bind(&[name(section)?])?,
            );
        }
        self.0.batch(statements).await?;
        Ok(())
    }

    pub async fn set_place(&self, place: Option<Place>) -> Result<()> {
        let statement = match place {
            Some(Place { latitude, longitude }) => self
                .0
                .prepare(
                    "INSERT INTO place (id, latitude, longitude) VALUES (1, ?, ?)
                     ON CONFLICT (id) DO UPDATE SET latitude = excluded.latitude, longitude = excluded.longitude",
                )
                .bind(&[latitude.into(), longitude.into()])?,
            None => self.0.prepare("DELETE FROM place"),
        };
        statement.run().await?;
        Ok(())
    }
}
