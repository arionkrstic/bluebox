#![forbid(unsafe_code)]

#[path = "desktop/info.rs"]
mod info;
#[path = "desktop/sampling.rs"]
mod sampling;
#[path = "desktop/preferences.rs"]
mod settings;
#[path = "desktop/shell.rs"]
mod shell;

use bluebox::{
    desktop::{Desktop, Tab},
    history::History,
    preferences::{PreferenceStore, Preferences, SaveError, SaveOutcome, Theme},
};
use rune::{AppSpec, Cx, El, Key, KeyEvent, Tx, WakeKey};
const SAMPLE_CLOCK: WakeKey = WakeKey::new(1);

#[derive(Default)]
struct State {
    desktop: Desktop,
    prefs: Preferences,
    store: Option<PreferenceStore>,
    history: History,
    info: info::InfoState,
    settings: settings::SettingsState,
    sampler: Option<sampling::Sampler>,
    sampler_note: Option<&'static str>,
    collecting: bool,
    refresh_queued: bool,
    sample_due: Option<f64>,
    last_visible: Option<bool>,
}

impl State {
    fn open() -> Self {
        let mut app = Self {
            desktop: Desktop::from_host(),
            ..Self::default()
        };
        app.load_preferences(PreferenceStore::for_user());
        app
    }
    fn load_preferences(&mut self, store: Result<PreferenceStore, String>) {
        self.store = None;
        self.prefs = Preferences::default();
        match store {
            Ok(mut store) => match store.load() {
                Ok(prefs) => {
                    self.prefs = prefs;
                    self.store = Some(store);
                }
                Err(error) => {
                    self.settings.storage_note = Some(format!(
                        "{error} Changes are session-only; the original file will not be overwritten."
                    ))
                }
            },
            Err(_) => self.settings.storage_note = Some(
                "No local preferences directory is available. Changes last for this session only."
                    .into(),
            ),
        }
    }
    fn save_preferences(&mut self) {
        let attempted = self.store.as_mut().map(|store| store.save(&self.prefs));
        self.show_save_outcome(attempted);
    }
    fn show_save_outcome(&mut self, attempted: Option<Result<SaveOutcome, SaveError>>) {
        let (note, retry) = match attempted {
            Some(Ok(SaveOutcome::Saved)) => {
                ("Saved on this device. No runtime was changed.", false)
            }
            Some(Ok(SaveOutcome::DurabilityUnverified)) => (
                "The preferences file was replaced, but the system could not confirm it will survive a power loss. No runtime was changed.",
                false,
            ),
            Some(Err(SaveError::ReloadRequired)) => (
                "Not saved: the preferences file changed or is unreadable. Close and reopen Bluebox before saving. The original file was preserved.",
                false,
            ),
            Some(Err(SaveError::Busy)) => (
                "Not saved: another window is saving preferences. You can retry.",
                true,
            ),
            Some(Err(SaveError::NotWritten)) => (
                "Not saved to disk. These choices last for this session only.",
                true,
            ),
            None => (
                "Not saved to disk. These choices last for this session only.",
                false,
            ),
        };
        self.settings.storage_note = Some(note.into());
        self.settings.write_pending = retry;
    }
    fn dark(&self, system_dark: bool) -> bool {
        self.prefs.theme.dark(system_dark)
    }
    fn toggle_theme(&mut self, system_dark: bool) {
        self.prefs.theme = if self.dark(system_dark) {
            Theme::Light
        } else {
            Theme::Dark
        };
        self.save_preferences();
    }
    fn invalidate_sampling(&mut self) {
        if let Some(worker) = self.sampler.as_mut() {
            worker.invalidate();
        }
        self.sample_due = None;
        self.refresh_queued = false;
        self.collecting = false;
    }
    fn select_tab(&mut self, tab: Tab) {
        if self.desktop.tab() != tab {
            self.invalidate_sampling();
            self.settings.conceal();
            self.info.collapse();
            self.desktop.select(tab);
        }
    }
    fn toggle_sampling(&mut self) {
        self.info.paused = !self.info.paused;
        self.invalidate_sampling();
    }
    fn refresh_resources(&mut self, tx: &mut Tx) {
        if self.desktop.tab() == Tab::Info && !self.info.paused && self.sampler.is_some() {
            // A manual refresh is coalesced with the next eligible sample. Never
            // advance a rate baseline twice just because two controls fired.
            self.refresh_queued = true;
            tx.request_poll();
        }
    }
    fn collect_on(&mut self, visible: bool, now: f64, tx: &mut Tx) -> bool {
        let active = visible
            && self.desktop.tab() == Tab::Info
            && !self.info.paused
            && self.sampler.is_some();
        if !active {
            if self.collecting {
                self.invalidate_sampling();
            }
            tx.cancel_wake(SAMPLE_CLOCK);
            return false;
        }
        self.collecting = true;
        let worker = self.sampler.as_mut().expect("active has a worker");
        let result = worker.take().and_then(|obs| {
            if obs.is_some() {
                // Bound the start of a new acquisition relative to completion of
                // the last one, not the possibly much earlier request to start it.
                self.sample_due = Some(now + 1.0);
            }
            if self.sample_due.is_none_or(|due| now >= due) {
                worker.request()?;
                self.sample_due = Some(now + 1.0);
            }
            Ok(obs)
        });
        match result {
            Ok(obs) => {
                if let Some(due) = self.sample_due {
                    tx.wake_at_key(SAMPLE_CLOCK, due);
                }
                let Some(obs) = obs else { return false };
                // Only the current sampler generation, with at most one outstanding
                // request, can reach this ordered-input path. Never merge timelines.
                let completed_refresh = std::mem::take(&mut self.refresh_queued);
                let epoch = self.history.clock_epoch();
                let changed = self.history.record_live(obs);
                if epoch != self.history.clock_epoch() {
                    self.info.clear_history_cursor();
                }
                changed || completed_refresh
            }
            Err(()) => {
                self.sampler = None;
                self.sampler_note =
                    Some("Resource sampling stopped. No new measurements are available.");
                self.collecting = false;
                self.refresh_queued = false;
                tx.cancel_wake(SAMPLE_CLOCK);
                true
            }
        }
    }
}

fn setup(s: &mut State, wake: rune::Waker) {
    let unavailable = if cfg!(target_os = "linux") {
        None
    } else if cfg!(windows) {
        Some("Resource measurements are not implemented on Windows in this build.")
    } else {
        Some("Resource measurements are not implemented on this platform in this build.")
    };
    install_sampler(s, wake, unavailable);
}
fn install_sampler(s: &mut State, wake: rune::Waker, unavailable: Option<&'static str>) {
    if let Some(reason) = unavailable {
        s.sampler = None;
        s.sampler_note = Some(reason);
        return;
    }
    match sampling::Sampler::start(wake) {
        Ok(worker) => s.sampler = Some(worker),
        Err(_) => {
            s.sampler_note = Some("Resource sampling is unavailable. No measurements were taken.")
        }
    }
}
fn poll(s: &mut State, now: f64, tx: &mut Tx) -> bool {
    let visible = tx.window_visible();
    let concealed = s.last_visible.replace(visible) != Some(false) && !visible;
    if concealed {
        s.settings.conceal();
        s.info.clear_hover();
    }
    s.collect_on(visible, now, tx) || concealed
}
fn view(s: &State, cx: &mut Cx<State>) -> El {
    shell::view(s, cx).on_window_focus(|s: &mut State, focused, _| {
        if !focused {
            s.settings.conceal();
            s.info.clear_hover();
        }
    })
}
fn key(s: &mut State, event: &KeyEvent, tx: &mut Tx) -> bool {
    event.key == Key::Escape && s.desktop.tab() == Tab::Info && s.info.collapse_and_restore(tx)
}
fn main() {
    rune::run(AppSpec {
        min_size: Some(shell::MIN_SIZE),
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(key),
        ..AppSpec::new("Bluebox", shell::SIZE, State::open, view)
    });
}

#[cfg(test)]
#[path = "desktop/acceptance.rs"]
mod acceptance;
