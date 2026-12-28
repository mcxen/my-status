use std::ptr;

use objc2_core_foundation::{CFDictionary, CFNumber, CFRetained, CFString};
use objc2_core_graphics::{CGEventSource, CGEventSourceStateID, CGEventType};
use objc2_io_kit::IOPMCopyAssertionsStatus;

const AWAY_SECONDS: f64 = 600.0;
const ANY_INPUT: CGEventType = CGEventType(u32::MAX);

pub fn is_away() -> bool {
    let idle =
        CGEventSource::seconds_since_last_event_type(CGEventSourceStateID::CombinedSessionState, ANY_INPUT);
    idle > AWAY_SECONDS && !is_display_kept_on()
}

// A video or a call keeps the display on while the keyboard and mouse rest.
fn is_display_kept_on() -> bool {
    let mut status: *const CFDictionary = ptr::null();
    unsafe { IOPMCopyAssertionsStatus(&mut status) };
    let Some(status) = ptr::NonNull::new(status.cast_mut()) else { return false };
    let status: CFRetained<CFDictionary<CFString, CFNumber>> =
        unsafe { CFRetained::cast_unchecked(CFRetained::from_raw(status)) };
    status
        .get(&CFString::from_static_str("PreventUserIdleDisplaySleep"))
        .and_then(|count| count.as_i64())
        .is_some_and(|count| count > 0)
}
