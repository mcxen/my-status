use device::Track;
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::ns_string;
use protocol::PlaybackState;

use super::run_script;

// MediaRemote is private to macOS and answers only programs of Apple, such as osascript.
const PLAYING: &str = r#"
use framework "Foundation"
set foundation to current application
(foundation's NSBundle's bundleWithPath:"/System/Library/PrivateFrameworks/MediaRemote.framework")'s load()
set request to foundation's NSClassFromString("MRNowPlayingRequest")
set player to request's localNowPlayingPlayerPath()'s client()'s bundleIdentifier() as text
if player is not "com.tencent.QQMusicMac" then return
set info to request's localNowPlayingItem()'s nowPlayingInfo()
set title to info's objectForKey:"kMRMediaRemoteNowPlayingInfoTitle"
set artist to info's objectForKey:"kMRMediaRemoteNowPlayingInfoArtist"
if title is missing value or artist is missing value then return
set isPlaying to request's localIsPlaying() as boolean
return (isPlaying as text) & linefeed & (title as text) & linefeed & (artist as text)"#;

pub fn track() -> Option<Track> {
    // macOS still knows the last song after QQ Music has quit.
    let id = ns_string!("com.tencent.QQMusicMac");
    if NSRunningApplication::runningApplicationsWithBundleIdentifier(id).is_empty() {
        return None;
    }
    parse(&run_script(PLAYING)?)
}

fn parse(answer: &str) -> Option<Track> {
    let mut lines = answer.lines();
    let state = match lines.next()? {
        "true" => PlaybackState::Playing,
        "false" => PlaybackState::Paused,
        _ => return None,
    };
    Some(Track { state, title: lines.next()?.into(), artist: lines.next()?.into() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn songs() {
        let track = parse("true\nA - B\nC\n").unwrap();
        assert_eq!((track.title.as_str(), track.artist.as_str()), ("A - B", "C"));
        assert!(track.state == PlaybackState::Playing);
        assert!(parse("false\nA\nB\n").unwrap().state == PlaybackState::Paused);
    }

    #[test]
    fn no_song() {
        assert!(parse("").is_none());
        assert!(parse("\n").is_none());
        assert!(parse("true\nA\n").is_none());
    }
}
