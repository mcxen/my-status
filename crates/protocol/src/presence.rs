use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use crate::Refused;

pub const HEARTBEAT_SECONDS: u32 = 60;
pub const LEASE_SECONDS: u32 = 120;
const LEASE_RANGE: RangeInclusive<u32> = 30..=120;

const DISPLAY_NAME: usize = 120;
const CUSTOM_LABEL: usize = 80;
const MEDIA_TEXT: usize = 300;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PresenceRequest {
    pub meta: PresenceMeta,
    pub data: PresenceData,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PresenceClearRequest {
    pub meta: PresenceMeta,
    pub data: PresenceClearData,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PresenceMeta {
    pub sequence: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PresenceData {
    pub availability: Availability,
    pub lease: Lease,
    pub application: Option<Application>,
    pub media: Option<Media>,
    pub load: Option<Load>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PresenceClearData {
    pub reason: ClearReason,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PresenceState {
    pub projection: Option<PresenceProjection>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PresenceProjection {
    pub availability: Availability,
    pub updated_at: String,
    pub expires_at: String,
    pub application: Option<Application>,
    pub media: Option<Media>,
    pub load: Option<Load>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase")]
pub enum Availability {
    Idle,
    Active,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase")]
pub enum ClearReason {
    Paused,
    Sleep,
    Shutdown,
    PrivacyChanged,
    ConnectionRemoved,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Lease {
    pub ttl_seconds: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Application {
    pub display_name: String,
    pub activity: Option<Activity>,
    pub icon: Option<Icon>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Activity {
    pub key: Option<AppCategory>,
    pub custom_label: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Icon {
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Media {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub playback: Playback,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Playback {
    pub state: PlaybackState,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Load {
    pub cpu_percent: u8,
    pub memory: Usage,
    pub disk: Usage,
}

/// In bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Usage {
    pub used: u64,
    pub total: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
#[serde(rename_all = "camelCase")]
pub enum PlaybackState {
    Playing,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS, utoipa::ToSchema), ts(export, export_to = "protocol.ts"))]
pub enum AppCategory {
    #[serde(rename = "public.app-category.action-games")]
    ActionGames,
    #[serde(rename = "public.app-category.adventure-games")]
    AdventureGames,
    #[serde(rename = "public.app-category.arcade-games")]
    ArcadeGames,
    #[serde(rename = "public.app-category.board-games")]
    BoardGames,
    #[serde(rename = "public.app-category.business")]
    Business,
    #[serde(rename = "public.app-category.card-games")]
    CardGames,
    #[serde(rename = "public.app-category.casino-games")]
    CasinoGames,
    #[serde(rename = "public.app-category.developer-tools")]
    DeveloperTools,
    #[serde(rename = "public.app-category.dice-games")]
    DiceGames,
    #[serde(rename = "public.app-category.education")]
    Education,
    #[serde(rename = "public.app-category.educational-games")]
    EducationalGames,
    #[serde(rename = "public.app-category.entertainment")]
    Entertainment,
    #[serde(rename = "public.app-category.family-games")]
    FamilyGames,
    #[serde(rename = "public.app-category.finance")]
    Finance,
    #[serde(rename = "public.app-category.games")]
    Games,
    #[serde(rename = "public.app-category.graphics-design")]
    GraphicsDesign,
    #[serde(rename = "public.app-category.healthcare-fitness")]
    HealthcareFitness,
    #[serde(rename = "public.app-category.kids-games")]
    KidsGames,
    #[serde(rename = "public.app-category.lifestyle")]
    Lifestyle,
    #[serde(rename = "public.app-category.medical")]
    Medical,
    #[serde(rename = "public.app-category.music")]
    Music,
    #[serde(rename = "public.app-category.music-games")]
    MusicGames,
    #[serde(rename = "public.app-category.news")]
    News,
    #[serde(rename = "public.app-category.photography")]
    Photography,
    #[serde(rename = "public.app-category.productivity")]
    Productivity,
    #[serde(rename = "public.app-category.puzzle-games")]
    PuzzleGames,
    #[serde(rename = "public.app-category.racing-games")]
    RacingGames,
    #[serde(rename = "public.app-category.reference")]
    Reference,
    #[serde(rename = "public.app-category.role-playing-games")]
    RolePlayingGames,
    #[serde(rename = "public.app-category.simulation-games")]
    SimulationGames,
    #[serde(rename = "public.app-category.social-networking")]
    SocialNetworking,
    #[serde(rename = "public.app-category.sports")]
    Sports,
    #[serde(rename = "public.app-category.sports-games")]
    SportsGames,
    #[serde(rename = "public.app-category.strategy-games")]
    StrategyGames,
    #[serde(rename = "public.app-category.travel")]
    Travel,
    #[serde(rename = "public.app-category.trivia-games")]
    TriviaGames,
    #[serde(rename = "public.app-category.utilities")]
    Utilities,
    #[serde(rename = "public.app-category.video")]
    Video,
    #[serde(rename = "public.app-category.weather")]
    Weather,
    #[serde(rename = "public.app-category.word-games")]
    WordGames,
}

impl Lease {
    pub fn seconds(&self) -> u32 {
        self.ttl_seconds.clamp(*LEASE_RANGE.start(), *LEASE_RANGE.end())
    }
}

impl PresenceData {
    pub fn check(&self) -> Result<(), Refused> {
        let shared = self.application.is_some() || self.media.is_some();
        if shared != (self.availability == Availability::Active) {
            return Err(Refused("availability"));
        }
        if let Some(application) = &self.application {
            label(&application.display_name, DISPLAY_NAME)?;
            if let Some(Activity { custom_label: Some(custom), .. }) = &application.activity {
                label(custom, CUSTOM_LABEL)?;
            }
            if let Some(icon) = &application.icon {
                icon.check()?;
            }
        }
        if let Some(media) = &self.media {
            if media.title.is_none() && media.artist.is_none() {
                return Err(Refused("media identity"));
            }
            for value in [&media.title, &media.artist].into_iter().flatten() {
                text(value, MEDIA_TEXT)?;
            }
        }
        if let Some(Load { cpu_percent, memory, disk }) = &self.load
            && (*cpu_percent > 100 || memory.used > memory.total || disk.used > disk.total)
        {
            return Err(Refused("load"));
        }
        Ok(())
    }
}

impl Icon {
    // Icons are served by the page itself, so visitors are never sent to another host.
    fn check(&self) -> Result<(), Refused> {
        let name = self.url.strip_prefix("/icons/").and_then(|file| file.strip_suffix(".png"));
        match name {
            Some(name) if name.bytes().all(|byte| byte.is_ascii_lowercase() || byte == b'-') => Ok(()),
            _ => Err(Refused("icon url")),
        }
    }
}

pub(crate) fn text(value: &str, limit: usize) -> Result<(), Refused> {
    if value.is_empty()
        || value.trim() != value
        || value.chars().count() > limit
        || value.contains(char::is_control)
    {
        return Err(Refused("text"));
    }
    Ok(())
}

// Labels are written by the owner. One that looks like an address or a path
// means a rule on the device let raw data through.
fn label(value: &str, limit: usize) -> Result<(), Refused> {
    text(value, limit)?;
    if value.contains(['/', '\\', '@', '?', '=']) {
        return Err(Refused("label looks like an address"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SNAPSHOT: &str = r#"{
        "availability": "active",
        "lease": {"ttlSeconds": 120},
        "application": {
            "displayName": "Google Chrome",
            "activity": {"key": "public.app-category.productivity", "customLabel": "GitHub"},
            "icon": {"url": "/icons/google-chrome.png"}
        },
        "media": {
            "title": "Song",
            "artist": null,
            "playback": {"state": "playing"}
        },
        "load": {
            "cpuPercent": 12,
            "memory": {"used": 11, "total": 16},
            "disk": {"used": 210, "total": 460}
        }
    }"#;

    fn snapshot(from: &str, to: &str) -> Result<PresenceData, serde_json::Error> {
        assert!(SNAPSHOT.contains(from), "{from}");
        serde_json::from_str(&SNAPSHOT.replace(from, to))
    }

    #[test]
    fn complete_snapshot() {
        assert_eq!(snapshot("", "").unwrap().check(), Ok(()));
    }

    #[test]
    fn refused_values() {
        for (from, to) in [
            (r#""availability": "active""#, r#""availability": "idle""#),
            ("Google Chrome", "github.com/me/secret"),
            ("GitHub", "me@example.com"),
            ("GitHub", ""),
            ("GitHub", " GitHub"),
            ("GitHub", "C:\\\\Users"),
            (r#""Song""#, "null"),
            ("/icons/google-chrome.png", "https://tracker.example/a.png"),
            ("/icons/google-chrome.png", "/icons/../secret.png"),
            (r#""cpuPercent": 12"#, r#""cpuPercent": 101"#),
            (r#""used": 11"#, r#""used": 17"#),
            (r#""used": 210"#, r#""used": 461"#),
        ] {
            assert!(snapshot(from, to).unwrap().check().is_err(), "{to}");
        }
        assert!(snapshot("Song", &"a".repeat(301)).unwrap().check().is_err());
    }

    #[test]
    fn unknown_fields() {
        assert!(snapshot(r#""icon":"#, r#""window": {"title": "secret.rs"}, "icon":"#).is_err());
        assert!(snapshot("public.app-category.productivity", "coding").is_err());
    }

    #[test]
    fn idle_snapshot() {
        let idle = PresenceData {
            availability: Availability::Idle,
            lease: Lease { ttl_seconds: LEASE_SECONDS },
            application: None,
            media: None,
            load: None,
        };
        assert_eq!(idle.check(), Ok(()));
    }

    #[test]
    fn lease_range() {
        for (asked, given) in [(1, 30), (90, 90), (9999, 120)] {
            assert_eq!(Lease { ttl_seconds: asked }.seconds(), given);
        }
    }

    #[test]
    fn clear_reasons() {
        let request: PresenceClearRequest =
            serde_json::from_str(r#"{"meta":{"sequence":2},"data":{"reason":"privacyChanged"}}"#).unwrap();
        assert_eq!(request.data.reason, ClearReason::PrivacyChanged);
    }
}
