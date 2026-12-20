use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Confirmed,
    Denied,
    Unavailable,
    Pending,
    Unknown,
}

pub struct Evidence {
    state: State,
    epoch: u64,
    observed: Instant,
    expires: Instant,
}

impl Evidence {
    pub fn new(state: State, epoch: u64, observed: Instant, expires: Instant) -> Self {
        Self {
            state,
            epoch,
            observed,
            expires,
        }
    }

    pub fn at(&self, epoch: u64, now: Instant) -> State {
        if self.epoch == epoch && self.observed <= now && now < self.expires {
            self.state
        } else {
            State::Unknown
        }
    }

    /// Call on each affected fact when a dependency changes, even within an epoch.
    pub fn invalidate(&mut self) {
        self.state = State::Unknown;
    }
}

#[cfg(test)]
mod tests {
    use super::{Evidence, State::*};
    use std::time::{Duration, Instant};

    #[test]
    fn only_fresh_same_session_evidence_retains_its_state() {
        let now = Instant::now();
        let expires = now + Duration::from_secs(1);
        for state in [Confirmed, Denied, Unavailable, Pending, Unknown] {
            let fact = Evidence::new(state, 7, now, expires);
            assert_eq!(fact.at(7, now), state);
            assert_eq!(fact.at(7, now - Duration::from_millis(1)), Unknown);
            assert_eq!(fact.at(8, now), Unknown);
            assert_eq!(fact.at(6, now), Unknown);
            assert_eq!(fact.at(7, expires), Unknown);
        }
    }

    #[test]
    fn explicit_denial_expires_at_the_deadline() {
        let now = Instant::now();
        let expires = now + Duration::from_secs(1);
        let grant = Evidence::new(Denied, 7, now, expires);
        assert_eq!(grant.at(7, now), Denied);
        assert_eq!(grant.at(7, expires), Unknown);
        assert_eq!(grant.at(7, expires + Duration::from_secs(1)), Unknown);
    }

    #[test]
    fn changed_send_grant_invalidates_send_but_not_read() {
        let now = Instant::now();
        let expires = now + Duration::from_secs(1);
        let read = Evidence::new(Confirmed, 7, now, expires);
        let mut send = Evidence { ..read };
        send.invalidate();
        assert_eq!(send.at(7, now), Unknown);
        assert_eq!(read.at(7, now), Confirmed);
    }
}
