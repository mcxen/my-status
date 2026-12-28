use js_sys::{Object, Reflect};
use protocol::{CalendarDate, Refused};
use worker::{Date, Env, Error, Result};

pub const DAY: i64 = 86_400_000;

pub fn now() -> i64 {
    Date::now().as_millis() as i64
}

pub fn timestamp(millis: i64) -> String {
    js_sys::Date::new(&(millis as f64).into()).to_iso_string().into()
}

pub fn parse(text: &str) -> Result<i64> {
    let millis = js_sys::Date::parse(text);
    if millis.is_finite() { Ok(millis as i64) } else { Err(Error::RustError("unexpected time".into())) }
}

pub fn days_before(date: &CalendarDate, days: i64) -> Result<CalendarDate> {
    timestamp(parse(date.as_str())? - days * DAY)[..10]
        .to_owned()
        .try_into()
        .map_err(|refused: Refused| Error::RustError(refused.to_string()))
}

pub fn local_date(env: &Env, millis: i64) -> Result<CalendarDate> {
    let options = Object::new();
    Reflect::set(&options, &"timeZone".into(), &env.var("TIMEZONE")?.to_string().into())?;
    // Swedish writes dates as ISO 8601 does.
    let date = js_sys::Date::new(&(millis as f64).into());
    String::from(date.to_locale_date_string("sv-SE", &options))
        .try_into()
        .map_err(|refused: Refused| Error::RustError(refused.to_string()))
}
