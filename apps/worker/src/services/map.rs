use futures_util::future::try_join_all;
use geo_types::{Coord, Geometry, LineString, Polygon};
use mvt_reader::{
    Reader,
    feature::{Feature, Value},
};
use protocol::{City, Place, PlaceMap};
use serde::Deserialize;
use worker::{Env, Error, Result};

use crate::http;

// A tile of this zoom is 23 km wide in England, so the view shows the cell and what is next to it.
const ZOOM: u32 = 10;
const EXTENT: f64 = 4096.0;
const PIXELS: f64 = 800.0;
const WIDTH: f64 = 720.0;
const HEIGHT: f64 = 480.0;
const CELL_DEGREES: f64 = 0.1;

#[derive(Deserialize)]
struct Tiles {
    tiles: Vec<String>,
}

pub async fn draw(env: &Env, place: &Place) -> Result<PlaceMap> {
    let Tiles { tiles } = http::ok(http::get(&env.var("MAP")?.to_string(), None).await?)?.json().await?;
    let template = tiles.first().ok_or_else(|| failed("no tiles"))?;
    let view = View::around(place);
    let tiles = view.tiles().map(|(x, y)| async move {
        let address = template
            .replace("{z}", &ZOOM.to_string())
            .replace("{x}", &x.to_string())
            .replace("{y}", &y.to_string());
        let bytes = http::ok(http::get(&address, None).await?)?.bytes().await?;
        Ok::<_, Error>((x, y, bytes))
    });
    let mut drawing = Drawing::new(view);
    for (x, y, bytes) in try_join_all(tiles).await? {
        drawing.add(x, y, bytes).map_err(failed)?;
    }
    Ok(drawing.map)
}

fn failed(error: impl ToString) -> Error {
    Error::RustError(error.to_string())
}

#[derive(Clone, Copy)]
struct View {
    x: f64,
    y: f64,
    cell_height: f64,
}

impl View {
    fn around(place: &Place) -> Self {
        let count = f64::from(1 << ZOOM);
        let y =
            |latitude: f64| (1.0 - latitude.to_radians().tan().asinh() / std::f64::consts::PI) / 2.0 * count;
        let half = CELL_DEGREES / 2.0;
        Self {
            x: (place.longitude + 180.0) / 360.0 * count,
            y: y(place.latitude),
            cell_height: y(place.latitude - half) - y(place.latitude + half),
        }
    }

    // The view is narrower than a tile, so the four around its middle cover it.
    fn tiles(self) -> impl Iterator<Item = (u32, u32)> {
        let count = 1 << ZOOM;
        let (left, top) = ((self.x - 0.5).floor() as i32, (self.y - 0.5).floor() as i32);
        [(0, 0), (1, 0), (0, 1), (1, 1)]
            .into_iter()
            .map(move |(x, y)| ((left + x).rem_euclid(count) as u32, (top + y).clamp(0, count - 1) as u32))
    }
}

struct Drawing {
    view: View,
    map: PlaceMap,
    city_distance: f64,
}

impl Drawing {
    fn new(view: View) -> Self {
        let cell_width = CELL_DEGREES / 360.0 * f64::from(1 << ZOOM) * PIXELS;
        let map = PlaceMap {
            width: WIDTH as u32,
            height: HEIGHT as u32,
            cell_width: cell_width.round() as u32,
            cell_height: (view.cell_height * PIXELS).round() as u32,
            built: String::new(),
            green: String::new(),
            water: String::new(),
            rivers: String::new(),
            roads: String::new(),
            main_roads: String::new(),
            city: None,
        };
        Self { view, map, city_distance: f64::INFINITY }
    }

    fn add(
        &mut self,
        x: u32,
        y: u32,
        bytes: Vec<u8>,
    ) -> std::result::Result<(), mvt_reader::error::ParserError> {
        let tile = Tile {
            left: (f64::from(x) - self.view.x) * PIXELS + WIDTH / 2.0,
            top: (f64::from(y) - self.view.y) * PIXELS + HEIGHT / 2.0,
        };
        let reader = Reader::new(bytes)?;
        for (index, layer) in reader.get_layer_names()?.iter().enumerate() {
            if !matches!(
                layer.as_str(),
                "landuse" | "landcover" | "park" | "water" | "waterway" | "transportation" | "place"
            ) {
                continue;
            }
            for feature in reader.get_features(index)? {
                let class = text(&feature, "class");
                let map = &mut self.map;
                let path = match (layer.as_str(), class) {
                    ("landuse", Some("residential")) => &mut map.built,
                    ("landcover", Some("wood")) | ("park", _) => &mut map.green,
                    ("water", _) => &mut map.water,
                    ("waterway", Some("river")) => &mut map.rivers,
                    ("transportation", Some("motorway" | "trunk")) => &mut map.main_roads,
                    ("transportation", Some("primary" | "secondary")) => &mut map.roads,
                    ("place", Some("city")) => {
                        self.name(&tile, &feature);
                        continue;
                    }
                    _ => continue,
                };
                tile.trace(&feature.geometry, path);
            }
        }
        Ok(())
    }

    fn name(&mut self, tile: &Tile, feature: &Feature) {
        let Geometry::MultiPoint(points) = &feature.geometry else { return };
        let (Some(point), Some(name)) = (points.0.first(), text(feature, "name")) else { return };
        let (x, y) = tile.position(point.0);
        let distance = (x - WIDTH / 2.0).hypot(y - HEIGHT / 2.0);
        let shown = (0.0..WIDTH).contains(&x) && (0.0..HEIGHT).contains(&y);
        if shown && distance < self.city_distance {
            self.city_distance = distance;
            self.map.city = Some(City { name: name.into(), x: x as u32, y: y as u32 });
        }
    }
}

fn text<'a>(feature: &'a Feature, key: &str) -> Option<&'a str> {
    match feature.properties.as_ref()?.get(key)? {
        Value::String(text) => Some(text),
        _ => None,
    }
}

struct Tile {
    left: f64,
    top: f64,
}

impl Tile {
    fn position(&self, Coord { x, y }: Coord<f32>) -> (f64, f64) {
        let scale = PIXELS / EXTENT;
        (self.left + f64::from(x) * scale, self.top + f64::from(y) * scale)
    }

    fn trace(&self, geometry: &Geometry<f32>, path: &mut String) {
        match geometry {
            Geometry::LineString(line) => self.line(line, "", path),
            Geometry::MultiLineString(lines) => lines.iter().for_each(|line| self.line(line, "", path)),
            Geometry::Polygon(polygon) => self.area(polygon, path),
            Geometry::MultiPolygon(polygons) => polygons.iter().for_each(|polygon| self.area(polygon, path)),
            _ => {}
        }
    }

    fn area(&self, polygon: &Polygon<f32>, path: &mut String) {
        self.line(polygon.exterior(), "Z", path);
        polygon.interiors().iter().for_each(|hole| self.line(hole, "Z", path));
    }

    fn line(&self, line: &LineString<f32>, end: &str, path: &mut String) {
        let mut points: Vec<(i32, i32)> = line
            .coords()
            .map(|&coord| self.position(coord))
            .map(|(x, y)| (x.round() as i32, y.round() as i32))
            .collect();
        points.dedup();
        let outside = |(x, y): &(i32, i32)| [*x < 0, *y < 0, *x > WIDTH as i32, *y > HEIGHT as i32];
        let beyond_one_edge = (0..4).any(|edge| points.iter().all(|point| outside(point)[edge]));
        if points.len() < 2 || beyond_one_edge {
            return;
        }
        for (index, (x, y)) in points.iter().enumerate() {
            let command = if index == 0 { 'M' } else { 'L' };
            path.push_str(&format!("{command}{x} {y}"));
        }
        path.push_str(end);
    }
}

#[cfg(test)]
mod tests {
    use geo_types::line_string;

    use super::*;

    const PLACE: Place = Place { latitude: 51.5, longitude: -0.1 };

    #[test]
    fn view() {
        let view = View::around(&PLACE);
        let tiles: Vec<_> = view.tiles().collect();
        assert_eq!(tiles, [(511, 340), (512, 340), (511, 341), (512, 341)]);
        let map = Drawing::new(view).map;
        assert_eq!((map.cell_width, map.cell_height), (228, 366));
    }

    #[test]
    fn lines() {
        let tile = Tile { left: 0.0, top: 0.0 };
        let mut path = String::new();
        let near = line_string![(x: 0.0, y: 0.0), (x: 1.0, y: 1.0), (x: 512.0, y: 1024.0)];
        tile.line(&near, "Z", &mut path);
        let far = line_string![(x: 0.0, y: 4000.0), (x: 512.0, y: 4096.0)];
        tile.line(&far, "", &mut path);
        assert_eq!(path, "M0 0L100 200Z");
    }
}
