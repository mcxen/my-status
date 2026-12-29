use serde::{Deserialize, Serialize};

use crate::Refused;

/// The middle of the cell the owner is in: 0.1 degrees each way, which is 11 km from north to south
/// and 7 km from west to east in England.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(deny_unknown_fields)]
pub struct Place {
    pub latitude: f64,
    pub longitude: f64,
}

impl Place {
    // A fixed grid and not random noise: many readings of noise average out to the exact place.
    pub fn around(latitude: f64, longitude: f64) -> Self {
        let middle = |degrees: f64| (degrees * 10.0).round() / 10.0;
        Self { latitude: middle(latitude), longitude: middle(longitude) }
    }

    pub fn check(&self) -> Result<(), Refused> {
        let on_earth = self.latitude.abs() <= 90.0 && self.longitude.abs() <= 180.0;
        if on_earth && *self == Self::around(self.latitude, self.longitude) {
            Ok(())
        } else {
            Err(Refused("place"))
        }
    }
}

/// What is around the place, as SVG path data from the upper left. The city is its only name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase")]
pub struct PlaceMap {
    pub width: u32,
    pub height: u32,
    /// The size of the cell, which lies in the middle.
    pub cell_width: u32,
    pub cell_height: u32,
    pub built: String,
    pub green: String,
    pub water: String,
    pub rivers: String,
    pub roads: String,
    pub main_roads: String,
    pub city: Option<City>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub struct City {
    pub name: String,
    pub x: u32,
    pub y: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells() {
        let place = Place::around(51.507_4, -0.127_8);
        assert_eq!(place, Place { latitude: 51.5, longitude: -0.1 });
        assert_eq!(place, Place::around(51.549, -0.051));
        assert_eq!(serde_json::to_string(&place).unwrap(), r#"{"latitude":51.5,"longitude":-0.1}"#);
        for tenth in -1800..=1800 {
            let degrees = f64::from(tenth) / 10.0;
            assert_eq!(Place::around(0.0, degrees).check(), Ok(()));
        }
    }

    #[test]
    fn refused_places() {
        for (latitude, longitude) in
            [(51.5074, -0.1), (51.5, -0.1278), (90.1, 0.0), (0.0, 180.1), (f64::NAN, 0.0)]
        {
            assert!(Place { latitude, longitude }.check().is_err());
        }
    }
}
