use std::time::Duration;

use protocol::{
    ClearReason, HEARTBEAT_SECONDS, PlaybackState, PresenceClearData, PresenceClearRequest, PresenceData,
    PresenceMeta, PresenceRequest,
};

use crate::{Observation, Rules, SendError};

const HEARTBEAT: Duration = Duration::from_secs(HEARTBEAT_SECONDS as u64);
const PAUSED_MEDIA: Duration = Duration::from_secs(5 * 60);

pub trait PresenceServer {
    fn put(&self, request: &PresenceRequest) -> Result<(), SendError>;
    fn clear(&self, request: &PresenceClearRequest) -> Result<(), SendError>;
}

pub struct Publisher<S> {
    server: S,
    sequence: u64,
    sent: Sent,
    paused_since: Option<Duration>,
}

enum Sent {
    Unknown,
    Nothing,
    Snapshot { data: Box<PresenceData>, at: Duration },
}

impl<S: PresenceServer> Publisher<S> {
    pub fn new(server: S) -> Self {
        Self { server, sequence: 0, sent: Sent::Unknown, paused_since: None }
    }

    pub fn publish(
        &mut self,
        rules: &Rules,
        mut observation: Observation,
        now: Duration,
    ) -> Result<(), SendError> {
        self.forget_paused_track(&mut observation, now);
        let data = rules.apply(observation);
        // The load changes with every reading, so it goes along instead of being a reason to send.
        if let Sent::Snapshot { data: last, at } = &self.sent
            && data == (PresenceData { load: data.load.clone(), ..PresenceData::clone(last) })
            && now.saturating_sub(*at) < HEARTBEAT
        {
            return Ok(());
        }
        let request = PresenceRequest { meta: self.next(now), data };
        self.sent = Sent::Unknown;
        self.server.put(&request)?;
        self.sent = Sent::Snapshot { data: Box::new(request.data), at: now };
        Ok(())
    }

    pub fn clear(&mut self, reason: ClearReason, now: Duration) -> Result<(), SendError> {
        if matches!(self.sent, Sent::Nothing) {
            return Ok(());
        }
        let request = PresenceClearRequest { meta: self.next(now), data: PresenceClearData { reason } };
        self.server.clear(&request)?;
        self.sent = Sent::Nothing;
        Ok(())
    }

    fn next(&mut self, now: Duration) -> PresenceMeta {
        self.sequence = (self.sequence + 1).max(now.as_millis() as u64);
        PresenceMeta { sequence: self.sequence }
    }

    fn forget_paused_track(&mut self, observation: &mut Observation, now: Duration) {
        match &observation.track {
            Some(track) if track.state == PlaybackState::Paused => {
                let since = *self.paused_since.get_or_insert(now);
                if now.saturating_sub(since) > PAUSED_MEDIA {
                    observation.track = None;
                }
            }
            _ => self.paused_since = None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use protocol::{Load, Usage};

    use super::*;
    use crate::Track;

    #[derive(Default)]
    struct Server {
        offline: Cell<bool>,
        calls: RefCell<Vec<(u64, &'static str)>>,
    }

    impl Server {
        fn record(&self, sequence: u64, call: &'static str) -> Result<(), SendError> {
            if self.offline.get() {
                return Err(SendError::Unreachable);
            }
            self.calls.borrow_mut().push((sequence, call));
            Ok(())
        }
    }

    impl PresenceServer for &Server {
        fn put(&self, request: &PresenceRequest) -> Result<(), SendError> {
            self.record(request.meta.sequence, if request.data.media.is_some() { "media" } else { "idle" })
        }

        fn clear(&self, request: &PresenceClearRequest) -> Result<(), SendError> {
            self.record(request.meta.sequence, "clear")
        }
    }

    fn playing(state: Option<PlaybackState>) -> Observation {
        let track = state.map(|state| Track { title: "Song".into(), artist: "Singer".into(), state });
        Observation { app: None, track, load: None }
    }

    const fn at(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }

    fn names(server: &Server) -> Vec<&'static str> {
        server.calls.borrow().iter().map(|(_, call)| *call).collect()
    }

    #[test]
    fn changes_and_heartbeats() {
        let server = Server::default();
        let mut publisher = Publisher::new(&server);
        let rules = Rules::default();
        for second in [100, 105, 159] {
            publisher.publish(&rules, playing(None), at(second)).unwrap();
        }
        assert_eq!(names(&server), ["idle"]);
        publisher.publish(&rules, playing(None), at(160)).unwrap();
        publisher.publish(&rules, playing(Some(PlaybackState::Playing)), at(161)).unwrap();
        assert_eq!(names(&server), ["idle", "idle", "media"]);
    }

    #[test]
    fn changed_load() {
        let server = Server::default();
        let mut publisher = Publisher::new(&server);
        let rules = Rules::default();
        for (second, cpu_percent) in [(100, 10), (105, 90), (160, 20)] {
            let usage = Usage { used: 1, total: 2 };
            let load = Load { cpu_percent, memory: usage.clone(), disk: usage };
            let observation = Observation { load: Some(load), ..playing(None) };
            publisher.publish(&rules, observation, at(second)).unwrap();
        }
        assert_eq!(names(&server), ["idle", "idle"]);
    }

    #[test]
    fn repeated_clear() {
        let server = Server::default();
        let mut publisher = Publisher::new(&server);
        publisher.clear(ClearReason::Paused, at(1)).unwrap();
        publisher.clear(ClearReason::Paused, at(2)).unwrap();
        assert_eq!(names(&server), ["clear"]);
    }

    #[test]
    fn failed_request() {
        let server = Server::default();
        let mut publisher = Publisher::new(&server);
        let rules = Rules::default();
        publisher.publish(&rules, playing(None), at(1)).unwrap();
        server.offline.set(true);
        assert!(publisher.publish(&rules, playing(Some(PlaybackState::Playing)), at(2)).is_err());
        assert!(publisher.clear(ClearReason::Sleep, at(3)).is_err());
        server.offline.set(false);
        publisher.clear(ClearReason::Sleep, at(4)).unwrap();
        publisher.publish(&rules, playing(None), at(5)).unwrap();
        assert_eq!(names(&server), ["idle", "clear", "idle"]);
    }

    #[test]
    fn increasing_sequence() {
        let server = Server::default();
        let mut publisher = Publisher::new(&server);
        let rules = Rules::default();
        publisher.publish(&rules, playing(None), at(10)).unwrap();
        publisher.clear(ClearReason::Paused, at(10)).unwrap();
        publisher.publish(&rules, playing(None), at(5)).unwrap();
        let sequences: Vec<u64> = server.calls.borrow().iter().map(|(sequence, _)| *sequence).collect();
        assert_eq!(sequences, [10_000, 10_001, 10_002]);
    }

    #[test]
    fn long_pause() {
        let server = Server::default();
        let mut publisher = Publisher::new(&server);
        let rules = Rules::default();
        for second in [0, 300, 301] {
            publisher.publish(&rules, playing(Some(PlaybackState::Paused)), at(second)).unwrap();
        }
        publisher.publish(&rules, playing(Some(PlaybackState::Playing)), at(302)).unwrap();
        assert_eq!(names(&server), ["media", "media", "idle", "media"]);
    }
}
