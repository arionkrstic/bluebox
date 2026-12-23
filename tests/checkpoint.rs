//! Offline contract experiment, not a service. Only discovery crosses process boundaries.
use bluebox::evidence::{Evidence, State::*};
use std::{
    process::Command,
    time::{Duration, Instant},
};

#[test]
fn two_clients_stop_at_discovery() {
    let clients = ["a", "b"].map(|label| {
        Command::new(env!("CARGO_BIN_EXE_bluebox"))
            .env_clear()
            .env("BLUEBOX_CLIENT", label)
            .env("BLUEBOX_ELIGIBLE", "1")
            .args(["setup-status", "--json"])
            .output()
            .unwrap()
    });
    for out in &clients {
        assert!(out.status.success() && out.stderr.is_empty());
        assert!(String::from_utf8_lossy(&out.stdout).contains(r#""next":"stop""#));
    }
    assert_eq!(clients[0].stdout, clients[1].stdout);
}

// One checkpoint, two synthetic principals, no transport or ambient authority.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Request {
    generation: u64,
    operation: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reply {
    Blocked,
    Denied,
    Conflict,
    WaitForUser,
}

#[derive(Clone)]
struct Lab {
    eligible: bool,
    epoch: u64,
    owner: u8,
    receipt: Option<Request>,
    downloads: u32,
    sends: u32,
    watching: bool,
}
impl Lab {
    fn advance(&mut self, peer: u8, r: Request, grant: &Evidence, now: Instant) -> Reply {
        if !self.eligible {
            return Reply::Blocked;
        }
        if peer != self.owner || grant.at(self.epoch, now) != Confirmed {
            return Reply::Denied;
        }
        if let Some(prev) = self.receipt {
            // A receipt is historical, never permission to proceed.
            if r.operation != prev.operation {
                return Reply::Denied;
            }
            return if r == prev {
                Reply::WaitForUser
            } else {
                Reply::Conflict
            };
        }
        if r.generation != self.epoch {
            return Reply::Denied;
        }
        self.downloads += 1;
        self.receipt = Some(r);
        Reply::WaitForUser
    }
    fn session_event(&mut self, event: &Evidence, now: Instant) -> bool {
        if self.receipt.is_none() || self.watching || event.at(self.epoch, now) != Confirmed {
            return false;
        }
        self.watching = true;
        true
    }
    fn dispatch(&mut self, session: &Evidence, send: &Evidence, now: Instant) {
        if session.at(self.epoch, now) != Confirmed {
            self.watching = false;
        }
        if self.watching && send.at(self.epoch, now) == Confirmed {
            self.sends += 1;
        }
    }
}

#[test]
fn checkpoint_and_dispatch_recheck_their_own_authority() {
    let now = Instant::now();
    let expires = now + Duration::from_secs(30);
    let fresh = |epoch| Evidence::new(Confirmed, epoch, now, expires);
    let r = Request {
        generation: 1,
        operation: 7,
    };
    for (owner, other) in [(1, 2), (2, 1)] {
        let mut lab = Lab {
            eligible: false,
            epoch: 1,
            owner,
            receipt: None,
            downloads: 0,
            sends: 0,
            watching: false,
        };
        let old = fresh(1);
        assert_eq!(lab.advance(owner, r, &old, now), Reply::Blocked);
        assert_eq!(lab.downloads, 0);
        assert!(lab.receipt.is_none());
        lab.eligible = true;
        assert_eq!(lab.advance(owner, r, &old, expires), Reply::Denied);
        assert_eq!(lab.advance(owner, r, &old, now), Reply::WaitForUser);
        assert_eq!(lab.advance(other, r, &old, now), Reply::Denied);
        assert_eq!(lab.advance(owner, r, &old, now), Reply::WaitForUser);
        assert_eq!(
            lab.advance(owner, Request { generation: 2, ..r }, &old, now),
            Reply::Conflict
        );
        assert_eq!(
            lab.advance(owner, Request { operation: 8, ..r }, &old, now),
            Reply::Denied
        );
        assert!(!lab.watching);
        // Simulate a new owner epoch with the same journal, not a disk restart.
        let mut next = Lab { epoch: 2, ..lab };
        assert_eq!(next.advance(owner, r, &old, now), Reply::Denied);
        assert!(!next.session_event(&old, now));
        assert_eq!(next.advance(owner, r, &fresh(2), now), Reply::WaitForUser);
        assert_eq!(next.downloads, 1);
        let mut session = fresh(2);
        assert!(next.session_event(&session, now));
        assert!(!next.session_event(&session, now));
        next.dispatch(&session, &Evidence::new(Unknown, 2, now, expires), now);
        assert!(next.watching);
        let send = fresh(2);
        let mut control = next.clone();
        control.dispatch(&session, &send, now);
        assert_eq!(control.sends, 1);
        session.invalidate();
        next.dispatch(&session, &send, now);
        assert_eq!(next.sends, 0);
        assert!(!next.watching);
    }
}
