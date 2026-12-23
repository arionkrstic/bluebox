//! Offline acceptance for the same state, view and action handlers used by the executable.
use super::*;
use bluebox::history::{MetricReading, Observation};
use rune::{Env, Runtime};
use std::{
    sync::{Arc, mpsc},
    time::{Duration, UNIX_EPOCH},
};

const TIMEOUT: Duration = Duration::from_secs(3);

fn sample(n: u64) -> Observation {
    Observation {
        captured_at: UNIX_EPOCH + Duration::from_secs(n),
        readings: [MetricReading {
            bluebox: Some(0.),
            system: Some(5.),
        }; 4],
    }
}

fn window(state: State, dark: bool, scale: f32) -> Runtime<State> {
    let mut rt = Runtime::new(
        state,
        view,
        shell::SIZE,
        Env {
            system_dark: dark,
            scale,
        },
    );
    rt.on_key = Some(super::key);
    rt.frame(0.);
    rt
}

#[test]
fn real_worker_is_idle_until_requested_and_does_not_fill_gaps() {
    let (acks, ack) = mpsc::channel();
    let (saw_reset, resets) = mpsc::channel();
    let mut n = 40;
    let worker = sampling::Sampler::with_source(
        Arc::new(move || {
            let _ = acks.send(());
        }),
        move |reset| {
            let _ = saw_reset.send(reset);
            n += 1;
            sample(n)
        },
    )
    .unwrap();
    let mut s = State {
        sampler: Some(worker),
        ..State::default()
    };
    let mut tx = Tx::default();
    // Any number of polls while hidden/elsewhere must leave the worker asleep.
    for t in [0., 10., 500.] {
        assert!(!s.collect_on(false, t, &mut tx));
    }
    assert!(resets.try_recv().is_err());
    assert!(!s.collect_on(true, 500., &mut tx));
    ack.recv_timeout(TIMEOUT).unwrap();
    assert!(resets.recv_timeout(TIMEOUT).unwrap());
    assert!(s.collect_on(true, 500.5, &mut tx));
    assert_eq!(s.history.latest_second(), Some(41));
    // Polling a fresh view does not read counters again during the same interval.
    assert!(!s.collect_on(true, 500.7, &mut tx));
    s.select_tab(Tab::Display);
    assert!(!s.collect_on(true, 700., &mut tx));
    assert!(resets.try_recv().is_err());
    s.select_tab(Tab::Info);
    s.toggle_sampling();
    assert!(!s.collect_on(true, 800., &mut tx));
    assert!(resets.try_recv().is_err());
    s.toggle_sampling();
    assert!(!s.collect_on(true, 801., &mut tx));
    ack.recv_timeout(TIMEOUT).unwrap();
    assert!(resets.recv_timeout(TIMEOUT).unwrap());
    assert!(s.collect_on(true, 801.1, &mut tx));
    assert_eq!(s.history.latest_second(), Some(42));
    // Fixture supplies two actual wall-clock observations, not 300 made-up samples.
}

#[test]
fn stale_inflight_read_never_reaches_a_new_info_visit() {
    let (entered_tx, entered) = mpsc::channel();
    let (release_tx, release) = mpsc::channel();
    let (done_tx, done) = mpsc::channel();
    let mut count = 0;
    let worker = sampling::Sampler::with_source(
        Arc::new(move || {
            let _ = done_tx.send(());
        }),
        move |reset| {
            count += 1;
            let _ = entered_tx.send((count, reset));
            let _ = release.recv_timeout(TIMEOUT);
            sample(count)
        },
    )
    .unwrap();
    let mut s = State {
        sampler: Some(worker),
        ..State::default()
    };
    let mut tx = Tx::default();
    s.collect_on(true, 0., &mut tx);
    assert_eq!(entered.recv_timeout(TIMEOUT).unwrap(), (1, true));
    s.select_tab(Tab::Agents);
    s.collect_on(true, 0.1, &mut tx);
    release_tx.send(()).unwrap();
    s.select_tab(Tab::Info);
    // Stale completion is intentionally not a window wake. The next visible
    // deadline will drain it and request a fresh, reset-baseline observation.
    let until = std::time::Instant::now() + TIMEOUT;
    let mut timer = 1.;
    loop {
        assert!(!s.collect_on(true, timer, &mut tx));
        if let Ok(got) = entered.try_recv() {
            assert_eq!(got, (2, true));
            break;
        }
        assert!(std::time::Instant::now() < until);
        std::thread::sleep(Duration::from_millis(1));
        timer += 1.;
    }
    release_tx.send(()).unwrap();
    done.recv_timeout(TIMEOUT).unwrap();
    assert!(s.collect_on(true, timer + 0.1, &mut tx));
    assert_eq!(s.history.latest_second(), Some(2));
}

#[test]
fn theme_feedback_respects_motion_and_does_not_change_host_state() {
    for reduced in [false, true] {
        let mut rt = window(State::default(), false, 1.);
        rt.set_system_reduced_motion(reduced);
        rt.frame(0.016);
        let (x, y) = rt.find("theme").unwrap();
        rt.pointer_move(x, y);
        rt.frame(0.016);
        rt.pointer_down(x, y);
        rt.frame(0.016);
        rt.frame(0.04);
        let element = rt
            .elements()
            .into_iter()
            .find(|el| el.key.as_deref() == Some("theme"))
            .unwrap();
        assert_eq!(element.scale < 1., !reduced);
        rt.pointer_up(x, y);
        rt.frame(0.016);
        assert!(rt.state.dark(false));
        for _ in 0..70 {
            rt.frame(1. / 60.);
        }
        assert!(!rt.animating());
        assert_eq!(rt.state.desktop.service_status(), "unavailable");
        assert_eq!(rt.state.desktop.messaging_status(), "unknown");
    }
}

#[test]
fn native_tabs_and_metric_focus_do_not_move_the_navigation_or_promote_host_evidence() {
    for scale in [1., 2.] {
        let mut rt = window(
            State {
                desktop: Desktop::with_kvm("accessible"),
                ..State::default()
            },
            false,
            scale,
        );
        rt.set_system_reduced_motion(true);
        rt.frame(0.);
        let anchors = |rt: &Runtime<State>| {
            ["tab-display", "tab-info", "tab-settings", "tab-agents"].map(|id| rt.find(id).unwrap())
        };
        let initial = anchors(&rt);
        rt.click("info-cpu");
        assert!(rt.find("info-back").is_some(), "metric expanded");
        assert_eq!(anchors(&rt), initial);
        rt.key(KeyEvent {
            key: Key::Escape,
            mods: Default::default(),
        });
        rt.frame(0.016);
        assert!(rt.find("info-back").is_none());
        assert!(
            rt.elements()
                .iter()
                .any(|el| el.key.as_deref() == Some("info-cpu") && el.focused)
        );
        for tab in ["tab-display", "tab-settings", "tab-agents", "tab-info"] {
            rt.click(tab);
            assert_eq!(anchors(&rt), initial);
            assert_eq!(rt.state.desktop.kvm(), "accessible");
            assert_eq!(rt.state.desktop.messaging_status(), "unknown");
            assert_eq!(rt.state.desktop.service_status(), "unavailable");
        }
    }
}

#[test]
fn native_settings_persist_only_by_explicit_change_and_write_failure_is_visible() {
    let temp = std::env::temp_dir().join(format!("bluebox-view-prefs-{}", std::process::id()));
    // create_dir fails instead of using or deleting another test's directory.
    std::fs::create_dir(&temp).unwrap();
    let path = temp.join("private").join("preferences");
    let fresh = || {
        let mut state = State::default();
        state.load_preferences(Ok(PreferenceStore::at(path.clone())));
        state
    };
    let mut rt = window(fresh(), false, 1.);
    rt.click("tab-settings");
    assert!(
        !path.exists(),
        "opening a tab must not write a preferences file"
    );
    assert!(rt.state.prefs.requested.is_none());
    rt.click("theme");
    assert!(path.is_file());
    assert!(fresh().dark(false));
    let newer = b"BLUEBOX_PREFERENCES_V999\nfuture data\n";
    std::fs::write(&path, newer).unwrap();
    let mut read_only = window(fresh(), false, 1.);
    read_only.click("theme");
    assert!(read_only.state.store.is_none());
    assert_eq!(
        std::fs::read(&path).unwrap(),
        newer,
        "ordinary appearance changes must not destroy an unknown settings format"
    );
    let invalid = temp.join("not-a-directory");
    std::fs::write(&invalid, b"fixture").unwrap();
    rt.state
        .load_preferences(Ok(PreferenceStore::at(invalid.join("preferences"))));
    rt.click("theme");
    assert!(
        rt.state
            .settings
            .storage_note
            .as_deref()
            .is_some_and(|s| s.contains("Not saved"))
    );
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.text.as_deref().is_some_and(|s| s.contains("Not saved")))
    );
    assert_eq!(std::fs::read(&invalid).unwrap(), b"fixture");
    std::fs::remove_dir_all(temp).unwrap();
}

#[test]
fn draft_routes_do_not_apply_a_runtime_or_authorize_an_agent() {
    let mut rt = window(State::default(), false, 1.);
    rt.set_system_reduced_motion(true);
    rt.click("tab-settings");
    rt.click("memory-next");
    assert!(rt.state.prefs.requested.is_none());
    rt.click("request-save");
    assert!(rt.state.prefs.requested.is_some());
    assert_eq!(rt.state.desktop.service_status(), "unavailable");
    rt.click("config-ports");
    assert!(rt.find("requested-local-port").is_some());
    rt.click("tab-agents");
    rt.click("draft-health");
    let count = |rt: &Runtime<State>| {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("draft-count"))
            .and_then(|e| e.text)
            .unwrap()
    };
    assert!(count(&rt).starts_with("1 selected"));
    rt.click("draft-openclaw");
    assert!(count(&rt).starts_with("0 selected"));
    rt.click("draft-hermes");
    assert!(count(&rt).starts_with("1 selected"));
    assert!(rt.elements().iter().any(|e| {
        e.key.as_deref() == Some("agent-grants")
            && e.text
                .as_deref()
                .is_some_and(|s| s.contains("permissions: none"))
    }));
    rt.click("tab-settings");
    assert!(
        rt.find("requested-local-port").is_none(),
        "returning must not expose draft ports"
    );
}

#[test]
fn no_provider_means_no_worker_wake_or_invented_timestamp() {
    let mut s = State::default();
    let note = "Resource measurements are not implemented on Windows in this build.";
    install_sampler(
        &mut s,
        Arc::new(|| panic!("no provider is allowed to wake")),
        Some(note),
    );
    let mut tx = Tx::default();
    for t in [0., 1., 60., 3600.] {
        assert!(!s.collect_on(true, t, &mut tx));
        assert!(s.sampler.is_none());
        assert!(s.sample_due.is_none());
    }
    assert_eq!(s.history.latest_second(), None);
    let rt = window(s, false, 1.);
    assert!(
        rt.elements()
            .iter()
            .any(|e| e.text.as_deref() == Some(note))
    );
}

#[test]
fn ordered_sampler_recovers_immediately_after_the_host_clock_moves_back() {
    let (wake_tx, wake) = mpsc::channel();
    let mut clocks = [10_000, 6_400].into_iter();
    let worker = sampling::Sampler::with_source(
        Arc::new(move || {
            let _ = wake_tx.send(());
        }),
        move |_| sample(clocks.next().expect("exactly two observations requested")),
    )
    .unwrap();
    let mut s = State {
        sampler: Some(worker),
        ..Default::default()
    };
    let mut tx = Tx::default();
    for (t, wall) in [(0., 10_000), (1.25, 6_400)] {
        s.collect_on(true, t, &mut tx);
        wake.recv_timeout(TIMEOUT).unwrap();
        assert!(s.collect_on(true, t + 0.1, &mut tx));
        assert_eq!(s.history.latest_second(), Some(wall));
    }
    assert_eq!(s.history.clock_epoch(), 1);
}

#[test]
fn post_rename_warning_is_neither_a_false_failure_nor_an_offer_to_overwrite_again() {
    let mut s = State::default();
    s.select_tab(Tab::Settings);
    s.show_save_outcome(Some(Ok(SaveOutcome::DurabilityUnverified)));
    let rt = window(s, false, 1.);
    assert!(rt.elements().iter().any(|e| {
        e.text
            .as_deref()
            .is_some_and(|t| t.contains("file was replaced") && t.contains("power loss"))
    }));
    assert!(rt.find("preference-retry").is_none());
}

#[test]
fn other_windows_changes_survive_an_unrelated_native_theme_toggle() {
    let temp =
        std::env::temp_dir().join(format!("bluebox-sibling-view-prefs-{}", std::process::id()));
    std::fs::create_dir(&temp).unwrap();
    let path = temp.join("private").join("prefs");
    let fresh = || {
        let mut s = State::default();
        s.load_preferences(Ok(PreferenceStore::at(path.clone())));
        s
    };
    let mut first = window(fresh(), false, 1.);
    let mut second = window(fresh(), false, 1.);
    second.click("tab-settings");
    second.click("memory-next");
    second.click("request-save");
    let other_request = second.state.prefs.requested.unwrap();
    first.click("theme");
    first.click("tab-settings");
    assert!(
        first
            .state
            .settings
            .storage_note
            .as_deref()
            .is_some_and(|t| t.contains("changed"))
    );
    assert!(first.find("preference-retry").is_none());
    let reloaded = fresh();
    assert_eq!(reloaded.prefs.requested, Some(other_request));
    assert!(!reloaded.dark(false));
    std::fs::remove_dir_all(temp).unwrap();
}

#[test]
fn refresh_storm_cannot_reseed_rates_or_create_a_subsecond_spike() {
    let (arrived_tx, arrived) = mpsc::channel();
    let (count_tx, count) = mpsc::channel();
    let mut serial = 0;
    let worker = sampling::Sampler::with_source(
        Arc::new(move || {
            let _ = arrived_tx.send(());
        }),
        move |_| {
            serial += 1;
            let _ = count_tx.send(serial);
            sample(serial)
        },
    )
    .unwrap();
    let mut s = State {
        sampler: Some(worker),
        ..State::default()
    };
    let mut tx = Tx::default();
    assert!(!s.collect_on(true, 0., &mut tx));
    arrived.recv_timeout(TIMEOUT).unwrap();
    assert_eq!(count.recv_timeout(TIMEOUT).unwrap(), 1);
    assert!(s.collect_on(true, 0.005, &mut tx));
    for t in [0.50, 0.999, 1.001, 1.004] {
        s.refresh_resources(&mut tx);
        assert!(!s.collect_on(true, t, &mut tx));
    }
    assert!(s.refresh_queued && count.try_recv().is_err());
    assert_eq!(s.history.latest_second(), Some(1));
    assert!(!s.collect_on(true, 1.006, &mut tx));
    arrived.recv_timeout(TIMEOUT).unwrap();
    assert_eq!(count.recv_timeout(TIMEOUT).unwrap(), 2);
    assert!(s.collect_on(true, 1.01, &mut tx));
    assert!(!s.refresh_queued);
    assert_eq!(s.history.latest_second(), Some(2));
}
