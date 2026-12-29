//! Describes the server's API with the types it answers with. The test writes the document the site serves.

#![allow(dead_code)]

use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{IntoParams, IntoResponses, Modify, OpenApi};

use crate::*;

const DOCUMENT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/web/public/api/openapi.json");

#[derive(OpenApi)]
#[openapi(
    info(
        title = "my status API",
        version = "1.0.0",
        description = "What one person is doing now, their health and their spending. The public data is \
                       open to anyone; the full data needs an access token of the owner.",
        license(name = "MIT")
    ),
    servers((url = "https://status.kawa.ee")),
    paths(
        status, health, purchases, map, rates, quotas, balance, health_types, health_records, put_health_records, heart_rate,
        put_heart_rate, ledger, spending,
        put_presence, clear_presence, put_place, put_notice, admin, put_hidden
    ),
    tags(
        (name = "public", description = "Open to anyone, from any site"),
        (name = "owner", description = "Needs the owner's access token")
    ),
    modifiers(&Bearer)
)]
struct Api;

struct Bearer;

impl Modify for Bearer {
    fn modify(&self, document: &mut utoipa::openapi::OpenApi) {
        let scheme =
            HttpBuilder::new().scheme(HttpAuthScheme::Bearer).bearer_format("JWT").description(Some(
                "Access token for https://status.kawa.ee issued by https://auth.yiming1234.cn. See /auth.md.",
            ));
        let components = document.components.get_or_insert_default();
        components.add_security_scheme("bearer", SecurityScheme::Http(scheme.build()));
    }
}

#[derive(IntoParams)]
#[into_params(parameter_in = Query)]
struct PeriodQuery {
    /// The first day. 29 days before `to` if left out. A period has at most 366 days.
    from: Option<CalendarDate>,
    /// The last day. Today if left out.
    to: Option<CalendarDate>,
}

#[derive(IntoResponses)]
enum Refusals {
    /// The query or the body has another shape.
    #[response(status = 400)]
    Malformed(Problem),
    /// The token is missing, expired or not the owner's.
    #[response(status = 401)]
    Unauthorized(Problem),
}

/// What the owner is doing now, and roughly where
#[utoipa::path(get, path = "/api/status", tag = "public", security(()), responses(
    (status = 200, description = "A part is null while the owner hides it.", body = Status)
))]
fn status() {}

/// Sleep, steps and exercise
#[utoipa::path(get, path = "/api/health", tag = "public", security(()), responses(
    (status = 200, description = "The past 53 weeks by day and everything by month. Null while hidden.",
        body = Option<HealthHistory>)
))]
fn health() {}

/// How many purchases the owner made, by day and category
#[utoipa::path(get, path = "/api/purchases", tag = "public", security(()), responses(
    (status = 200, description = "The 31 days that end on the last complete day. Null while hidden.",
        body = Option<Spending>)
))]
fn purchases() {}

/// A map of the place without coordinates or streets, from OpenStreetMap
#[utoipa::path(get, path = "/api/map", tag = "public", security(()), responses(
    (status = 200, description = "SVG path data. Null when there is no place to show.", body = Option<PlaceMap>),
    (status = 502, description = "OpenFreeMap did not answer.", body = Problem)
))]
fn map() {}

/// What one pound was worth on the past working days, from the European Central Bank
#[utoipa::path(get, path = "/api/rates", tag = "public", security(()), responses(
    (status = 200, description = "Reference rates.", body = Rates),
    (status = 502, description = "The bank did not answer.", body = Problem)
))]
fn rates() {}

/// What is left of the owner's AI coding plans
#[utoipa::path(get, path = "/api/quotas", tag = "public", security(()), responses(
    (status = 200, description = "Null while hidden. A plan that did not answer is null.", body = Option<Quotas>)
))]
fn quotas() {}

/// What is left of the owner's prepaid API credit
#[utoipa::path(get, path = "/api/balance", tag = "owner", security((), ("bearer" = [])), responses(
    (status = 200, description = "Null for other people while hidden.", body = Option<Vec<Balance>>),
    (status = 401, description = "The token is expired or not the owner's.", body = Problem),
    (status = 502, description = "The service did not answer.", body = Problem)
))]
fn balance() {}

/// The Health types that are stored
#[utoipa::path(get, path = "/api/health/types", tag = "owner", security(("bearer" = [])), responses(
    (status = 200, description = "By identifier.", body = Vec<HealthType>), Refusals
))]
fn health_types() {}

/// Daily totals of the Health types
#[utoipa::path(get, path = "/api/health/records", tag = "owner", security(("bearer" = [])),
    params(
        PeriodQuery,
        ("type" = Option<String>, Query, description = "A HealthKit identifier. Every type if left out.",
            example = "HKQuantityTypeIdentifierHeartRate")
    ),
    responses((status = 200, description = "The days with data, oldest first.", body = HealthRecords), Refusals)
)]
fn health_records() {}

/// Replace the stored Health data from the first day sent to the last
#[utoipa::path(put, path = "/api/health/records", tag = "owner", security(("bearer" = [])),
    request_body(content = HealthRecords, description = "1 to 50 days, oldest first"),
    responses(
        (status = 204, description = "Stored."),
        (status = 413, description = "The body is over 2 MB.", body = Problem),
        (status = 422, description = "An unknown type, or days out of order.", body = Problem),
        Refusals
    )
)]
fn put_health_records() {}

/// The heart rate of the latest day, by half hour
#[utoipa::path(get, path = "/api/health/heart-rate", tag = "owner", security(("bearer" = [])), responses(
    (status = 200, description = "Earliest first. Empty before the first upload.", body = HeartRate), Refusals
))]
fn heart_rate() {}

/// Replace the heart rate with that of today
#[utoipa::path(put, path = "/api/health/heart-rate", tag = "owner", security(("bearer" = [])),
    request_body(content = HeartRate, description = "1 to 50 half hours, earliest first"),
    responses(
        (status = 204, description = "Stored. The day before is gone."),
        (status = 422, description = "Half hours out of order, or an impossible heart rate.", body = Problem),
        Refusals
    )
)]
fn put_heart_rate() {}

/// The ledger
#[utoipa::path(get, path = "/api/ledger", tag = "owner", security(("bearer" = [])), params(PeriodQuery), responses(
    (status = 200, description = "Entries, latest first. Money spent is negative, in minor units.",
        body = Vec<Entry>),
    Refusals
))]
fn ledger() {}

/// What each month cost by category
#[utoipa::path(get, path = "/api/spending", tag = "owner", security(("bearer" = [])), params(PeriodQuery), responses(
    (status = 200, description = "Oldest first. Counts purchases only, not transfers or refunds.",
        body = Vec<MonthSpending>),
    Refusals
))]
fn spending() {}

/// Publish what the owner is doing
#[utoipa::path(put, path = "/api/presence", tag = "owner", security(("bearer" = [])),
    request_body = PresenceRequest,
    responses(
        (status = 204, description = "Shown until the lease ends."),
        (status = 409, description = "A later sequence was already accepted.", body = Problem),
        (status = 422, description = "A text is too long or an icon is not one of the site's.", body = Problem),
        Refusals
    )
)]
fn put_presence() {}

/// Take it down before the lease ends
#[utoipa::path(post, path = "/api/presence/clear", tag = "owner", security(("bearer" = [])),
    request_body = PresenceClearRequest,
    responses(
        (status = 204, description = "Nothing is shown."),
        (status = 409, description = "A later sequence was already accepted.", body = Problem),
        Refusals
    )
)]
fn clear_presence() {}

/// Publish roughly where the owner is
#[utoipa::path(put, path = "/api/place", tag = "owner", security(("bearer" = [])),
    request_body(content = Option<Place>, description = "Null takes the place down"),
    responses(
        (status = 204, description = "Shown until another place replaces it. None before it is kept."),
        (status = 422, description = "More precise than a tenth of a degree, or not on earth.", body = Problem),
        Refusals
    )
)]
fn put_place() {}

/// Say what the owner is doing
#[utoipa::path(put, path = "/api/notice", tag = "owner", security(("bearer" = [])),
    request_body(content = Option<Notice>, description = "Null takes it down"),
    responses(
        (status = 204, description = "Shown until its time, or until another one replaces it."),
        (status = 422, description = "Empty, or longer than 60 characters.", body = Problem),
        Refusals
    )
)]
fn put_notice() {}

/// The owner's settings
#[utoipa::path(get, path = "/api/admin", tag = "owner", security((), ("bearer" = [])), responses(
    (status = 200, description = "Null for other people.", body = Option<Admin>),
    (status = 401, description = "The token is expired or not the owner's.", body = Problem)
))]
fn admin() {}

/// Choose the sections nobody else sees
#[utoipa::path(put, path = "/api/hidden", tag = "owner", security(("bearer" = [])),
    request_body = BTreeSet<Section>,
    responses((status = 204, description = "Stored."), Refusals)
)]
fn put_hidden() {}

#[test]
fn document() {
    let document = Api::openapi().to_pretty_json().unwrap();
    std::fs::write(DOCUMENT, document + "\n").unwrap();
}
