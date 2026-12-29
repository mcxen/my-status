use std::ptr::NonNull;

use device::Track;
use objc2_app_kit::NSRunningApplication;
use objc2_application_services::{
    AXError, AXIsProcessTrustedWithOptions, AXUIElement, kAXTrustedCheckOptionPrompt,
};
use objc2_core_foundation::{CFArray, CFBoolean, CFDictionary, CFRetained, CFString, CFType};
use objc2_foundation::ns_string;
use protocol::PlaybackState;

const TIMEOUT_SECONDS: f32 = 1.0;

/// Asks once for Accessibility, without which the player bar cannot be read.
pub fn request_access() {
    let options =
        CFDictionary::from_slices(&[unsafe { kAXTrustedCheckOptionPrompt }], &[CFBoolean::new(true)]);
    unsafe { AXIsProcessTrustedWithOptions(Some(options.as_opaque())) };
}

// QQ Music has no scripting interface. Its player bar describes the song to screen readers.
pub fn track() -> Option<Track> {
    let apps =
        NSRunningApplication::runningApplicationsWithBundleIdentifier(ns_string!("com.tencent.QQMusicMac"));
    let app = unsafe { AXUIElement::new_application(apps.firstObject()?.processIdentifier()) };
    unsafe { app.set_messaging_timeout(TIMEOUT_SECONDS) };
    let player = elements(&app, "AXWindows")
        .iter()
        .flat_map(|window| elements(window, "AXChildren"))
        .find(|element| description(element).as_deref() == Some("播放控制栏"))?;
    let labels: Vec<String> = elements(&player, "AXChildren").iter().filter_map(description).collect();
    parse(&labels)
}

fn parse(labels: &[String]) -> Option<Track> {
    let (title, artist) =
        labels.iter().find_map(|label| label.strip_prefix("歌曲名：")?.rsplit_once(" - 歌手名："))?;
    let state = labels.iter().find_map(|label| match label.as_str() {
        "暂停" => Some(PlaybackState::Playing),
        "播放" => Some(PlaybackState::Paused),
        _ => None,
    })?;
    Some(Track { title: title.into(), artist: artist.into(), state })
}

fn elements(element: &AXUIElement, name: &'static str) -> Vec<CFRetained<AXUIElement>> {
    let array = attribute(element, name).and_then(|value| value.downcast::<CFArray>().ok());
    let Some(array) = array else { return Vec::new() };
    let array: CFRetained<CFArray<CFType>> = unsafe { CFRetained::cast_unchecked(array) };
    array.iter().filter_map(|item| item.downcast::<AXUIElement>().ok()).collect()
}

fn description(element: &CFRetained<AXUIElement>) -> Option<String> {
    Some(attribute(element, "AXDescription")?.downcast::<CFString>().ok()?.to_string())
}

fn attribute(element: &AXUIElement, name: &'static str) -> Option<CFRetained<CFType>> {
    let mut value: *const CFType = std::ptr::null();
    let error =
        unsafe { element.copy_attribute_value(&CFString::from_static_str(name), NonNull::from(&mut value)) };
    let value = NonNull::new(value.cast_mut()).filter(|_| error == AXError::Success)?;
    Some(unsafe { CFRetained::from_raw(value) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(labels: &[&str]) -> Option<Track> {
        parse(&labels.iter().map(|label| label.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn player_bar() {
        let track = read(&["上一首", "暂停", "歌曲名：A - B - 歌手名：C - D", "评论"]).unwrap();
        assert_eq!((track.title.as_str(), track.artist.as_str()), ("A - B", "C - D"));
        assert!(track.state == PlaybackState::Playing);
        assert!(read(&["播放", "歌曲名：A - 歌手名：B"]).unwrap().state == PlaybackState::Paused);
    }

    #[test]
    fn empty_player_bar() {
        assert!(read(&["播放"]).is_none());
        assert!(read(&["歌曲名：A - 歌手名：B"]).is_none());
    }
}
