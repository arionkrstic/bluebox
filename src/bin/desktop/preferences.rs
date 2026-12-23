//! Native Settings and Agents panes: the former writes only Bluebox preferences,
//! the latter is a volatile permissions worksheet, not a gateway or grant store.
use crate::State;
use bluebox::{
    desktop::{Capability, Desktop},
    preferences::{
        CPU_COUNTS, DraftBook, Expiry, MEMORY_GIB, PERMISSIONS, Peer, Permission, Preferences,
        RuntimeRequest, Theme,
    },
};
use rune::{
    Cx, El, Key, KeyEvent, ScrollSpec, Spring, TextStyle, Tx, col, el, oklch, row, text, tok,
};

#[derive(Clone, Debug, PartialEq, Eq)]
struct RequestEditor {
    memory_gib: u8,
    vcpus: u8,
    local: String,
    peer: String,
}
impl From<RuntimeRequest> for RequestEditor {
    fn from(r: RuntimeRequest) -> Self {
        Self {
            memory_gib: r.memory_gib,
            vcpus: r.vcpus,
            local: r.local_port.to_string(),
            peer: r.peer_port.to_string(),
        }
    }
}
impl RequestEditor {
    fn read(&self) -> Result<RuntimeRequest, &'static str> {
        RuntimeRequest {
            memory_gib: self.memory_gib,
            vcpus: self.vcpus,
            local_port: RuntimeRequest::parse_port(&self.local)?,
            peer_port: RuntimeRequest::parse_port(&self.peer)?,
        }
        .validate()
    }
}

#[derive(Default)]
pub(crate) struct SettingsState {
    pub(crate) storage_note: Option<String>,
    pub(crate) write_pending: bool,
    editor: Option<RequestEditor>,
    ports_visible: bool,
    selection: Option<Port>,
    peer: Peer,
    drafts: DraftBook,
    review: Option<String>,
}
impl SettingsState {
    pub(crate) fn conceal(&mut self) {
        self.ports_visible = false;
        self.selection = None;
        self.review = None;
    }
    fn display(&self, stored: &Preferences) -> RequestEditor {
        self.editor
            .clone()
            .unwrap_or_else(|| stored.requested.unwrap_or_default().into())
    }
    fn edit(&mut self, stored: &Preferences) -> &mut RequestEditor {
        self.editor
            .get_or_insert_with(|| stored.requested.unwrap_or_default().into())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Port {
    Local,
    Peer,
}

#[derive(Clone, Copy)]
struct Paint {
    t: tok::Theme,
    accent: rune::Color,
}
impl Paint {
    fn new(dark: bool) -> Self {
        Self {
            t: tok::theme(dark),
            accent: oklch(if dark { 0.79 } else { 0.46 }, 0.14, 255.),
        }
    }
}
fn copy(p: Paint, key: &'static str, s: impl Into<String>) -> El {
    text(s.into())
        .key(key)
        .w_full()
        .wrap()
        .font(TextStyle::new(13., 450.).lh(18.))
        .color(p.t.text_secondary)
}
fn heading(p: Paint, key: &'static str, name: &'static str) -> El {
    text(name)
        .key(key)
        .role("heading")
        .font(TextStyle::new(15., 650.).lh(20.))
        .color(p.t.text)
}
fn card(p: Paint, key: &'static str, name: &'static str, items: Vec<El>) -> El {
    col()
        .key(key)
        .role("group")
        .label(name)
        .w_full()
        .shrink_by(0.)
        .gap(9.)
        .padding(14.)
        .radius(12.)
        .fill(p.t.card)
        .border(1., p.t.card_border)
        .child(heading(p, "heading", name))
        .children(items)
}
fn button(
    p: Paint,
    key: &'static str,
    name: impl Into<String>,
    active: Option<bool>,
    action: impl Fn(&mut State, &mut Tx) + 'static,
) -> El {
    let name = name.into();
    let mut b = el()
        .key(key)
        .role(if active.is_some() { "radio" } else { "button" })
        .label(name.clone())
        .focusable(true)
        .focus_ring(2., 2., p.accent)
        .center()
        .px(10.)
        .h(32.)
        .radius(7.)
        .fill(if active == Some(true) {
            p.t.indicator
        } else {
            p.t.control_track
        })
        .hover_fill(p.t.hover)
        .press_fill(p.t.press)
        .on_press(action);
    if let Some(on) = active {
        b = b.checked(on);
    }
    b.child(
        text(name)
            .font(TextStyle::new(13., 550.))
            .color(p.t.text)
            .a11y_hidden(),
    )
}
fn title(p: Paint, key: &'static str, name: &'static str) -> El {
    text(name)
        .key(key)
        .role("heading")
        .font(TextStyle::new(24., 650.).lh(30.))
        .color(p.t.text)
}
fn page(p: Paint, key: &'static str, name: &'static str, intro: &'static str) -> El {
    col()
        .key(key)
        .role("group")
        .label(name)
        .w_full()
        .grow(1.)
        .min_h(0.)
        .scroll(ScrollSpec::default())
        .padding(18.)
        .gap(12.)
        .child(title(p, "page-title", name))
        .child(copy(p, "page-subtitle", intro))
}
fn cols(wide: bool, left: El, right: El) -> El {
    if wide {
        row()
            .w_full()
            .gap(14.)
            .child(col().min_w(0.).grow(1.).gap(12.).child(left))
            .child(col().min_w(0.).grow(1.).gap(12.).child(right))
    } else {
        col().w_full().gap(12.).child(left).child(right)
    }
}
fn cycle(v: &mut u8, permitted: &[u8], forward: bool) {
    let len = permitted.len();
    let pos = permitted.iter().position(|k| k == v).unwrap_or(0);
    *v = permitted[(pos + if forward { 1 } else { len - 1 }) % len];
}
fn resource_choice(p: Paint, is_memory: bool, val: u8) -> El {
    let (name, prev, next, value) = if is_memory {
        ("Memory", "memory-prev", "memory-next", format!("{val} GiB"))
    } else {
        (
            "Processor",
            "cpu-prev",
            "cpu-next",
            format!("{val} vCPU{}", if val == 1 { "" } else { "s" }),
        )
    };
    let change = move |s: &mut State, fwd: bool| {
        let e = s.settings.edit(&s.prefs);
        if is_memory {
            cycle(&mut e.memory_gib, &MEMORY_GIB, fwd)
        } else {
            cycle(&mut e.vcpus, &CPU_COUNTS, fwd)
        }
    };
    row()
        .w_full()
        .gap(6.)
        .items_center()
        .child(
            text(name)
                .font(TextStyle::new(13., 500.))
                .color(p.t.text)
                .grow(1.),
        )
        .child(
            button(p, prev, "−", None, move |s, _| change(s, false))
                .label(format!("Previous requested {name}")),
        )
        .child(text(value).font(TextStyle::new(13., 550.)).color(p.t.text))
        .child(
            button(p, next, "+", None, move |s, _| change(s, true))
                .label(format!("Next requested {name}")),
        )
}

fn port_keys(s: &mut State, field: Port, ev: &KeyEvent) -> bool {
    if !s.settings.ports_visible {
        return false;
    }
    if ev.key == Key::Escape {
        s.settings.conceal();
        return true;
    }
    if ev.is_command('a') {
        s.settings.selection = Some(field);
        return true;
    }
    if ev.mods.cmd || ev.mods.ctrl || ev.mods.alt {
        return false;
    }
    let replace = s.settings.selection == Some(field);
    let e = s.settings.edit(&s.prefs);
    let value = match field {
        Port::Local => &mut e.local,
        Port::Peer => &mut e.peer,
    };
    match &ev.key {
        Key::Text(s) if !s.is_empty() && s.len() <= 5 && s.bytes().all(|b| b.is_ascii_digit()) => {
            if replace {
                value.clear();
            }
            if value.len() + s.len() <= 5 {
                value.push_str(s);
            }
        }
        Key::Backspace => {
            if replace {
                value.clear();
            } else {
                value.pop();
            }
        }
        Key::Delete => {
            value.clear();
        }
        _ => return false,
    }
    s.settings.selection = None;
    true
}
fn port_row(p: Paint, field: Port, value: &str, selected: bool) -> El {
    let (key, name) = match field {
        Port::Local => ("requested-local-port", "Local port"),
        Port::Peer => ("requested-peer-port", "Tailscale port"),
    };
    row()
        .w_full()
        .gap(7.)
        .items_center()
        .child(
            text(name)
                .font(TextStyle::new(13., 500.))
                .color(p.t.text)
                .grow(1.),
        )
        .child(
            el().key(key)
                .role("textbox")
                .focusable(true)
                .focus_ring(2., 2., p.accent)
                .label(format!(
                    "{name}: {}. Activate to replace; type digits.",
                    if value.is_empty() { "empty" } else { value }
                ))
                .w(88.)
                .h(32.)
                .center()
                .radius(6.)
                .fill(p.t.control_track)
                .border(1., if selected { p.accent } else { p.t.separator })
                .on_press(move |s: &mut State| s.settings.selection = Some(field))
                .on_key(move |s: &mut State, ev: &KeyEvent, _tx: &mut Tx| port_keys(s, field, ev))
                .child(
                    text(if value.is_empty() {
                        "—".to_owned()
                    } else {
                        value.to_owned()
                    })
                    .color(p.t.text)
                    .a11y_hidden(),
                ),
        )
}
fn configuration(s: &State, p: Paint) -> El {
    let e = s.settings.display(&s.prefs);
    let requested = s.prefs.requested;
    let saved = match requested {
        None => "Requested configuration: none.".into(),
        Some(r) => format!(
            "Requested: {} GiB, {} vCPU{}. Not applied.",
            r.memory_gib,
            r.vcpus,
            if r.vcpus == 1 { "" } else { "s" }
        ),
    };
    let mut parts = vec![
        copy(p, "requested-state", saved),
        copy(
            p,
            "effective-state",
            "Effective configuration: unavailable. Saving a request does not start or restart a VM.",
        ),
        resource_choice(p, true, e.memory_gib),
        resource_choice(p, false, e.vcpus),
    ];
    if e.memory_gib < 2 {
        parts.push(copy(
            p,
            "low-memory-hint",
            "Below the design’s 2 GiB messaging target. Runtime support is unverified.",
        ));
    }
    let ports = s.settings.ports_visible;
    parts.push(button(
        p,
        "config-ports",
        if ports {
            "Hide requested ports"
        } else {
            "Edit requested ports"
        },
        None,
        |s, _| {
            s.settings.ports_visible = !s.settings.ports_visible;
            s.settings.selection = None;
        },
    ));
    if ports {
        parts.extend([copy(p,"port-help","Proposal only. Click a number to replace it; Backspace removes a digit. Use distinct ports from 1024 to 65535."),
            port_row(p,Port::Local,&e.local,s.settings.selection==Some(Port::Local)),
            port_row(p,Port::Peer,&e.peer,s.settings.selection==Some(Port::Peer))]);
    } else {
        parts.push(copy(
            p,
            "port-mask",
            "Ports hidden. No listeners are opened.",
        ));
    }
    let req = e.read();
    let mut actions = col().gap(6.);
    match req {
        Ok(r) if Some(r) != requested => {
            actions = actions.child(button(
                p,
                "request-save",
                "Save local request",
                None,
                |s, _| {
                    // Revalidate at press time, not just when the button was rendered.
                    if let Ok(r) = s.settings.display(&s.prefs).read() {
                        s.prefs.requested = Some(r);
                        s.settings.editor = None;
                        s.settings.conceal();
                        s.save_preferences();
                    }
                },
            ));
        }
        Err(reason) => {
            parts.push(copy(p, "request-error", reason));
        }
        _ => {}
    }
    if s.settings.editor.is_some() {
        actions = actions.child(button(
            p,
            "request-undo",
            "Discard unsaved edits",
            None,
            |s, _| {
                s.settings.editor = None;
                s.settings.conceal();
            },
        ));
    }
    if requested.is_some() {
        actions = actions.child(button(
            p,
            "request-clear",
            "Remove local request",
            None,
            |s, _| {
                s.prefs.requested = None;
                s.settings.editor = None;
                s.settings.conceal();
                s.save_preferences();
            },
        ));
    }
    parts.push(actions);
    card(p, "settings-configuration", "Configuration request", parts)
}

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
    let p = Paint::new(s.dark(cx.system_dark()));
    let mut themes = row().role("radiogroup").label("Appearance").gap(4.);
    for (key, theme) in [
        ("pref-system", Theme::System),
        ("pref-light", Theme::Light),
        ("pref-dark", Theme::Dark),
    ] {
        themes = themes.child(button(
            p,
            key,
            theme.label(),
            Some(s.prefs.theme == theme),
            move |s, tx| {
                if s.prefs.theme != theme {
                    s.prefs.theme = theme;
                    s.save_preferences();
                    tx.color_motion(Spring::NONE);
                }
            },
        ));
    }
    let prefs = card(
        p,
        "settings-appearance",
        "Appearance",
        vec![
            themes,
            copy(
                p,
                "theme-hint",
                "Applies immediately. System follows the desktop’s appearance.",
            ),
        ],
    );
    let gate = Desktop::refusal(Capability::RuntimeManagement);
    let limits = card(
        p,
        "settings-capabilities",
        "Unavailable in this build",
        vec![
            copy(
                p,
                "settings-gate",
                format!("Restart unavailable: {}", gate.reason),
            ),
            copy(
                p,
                "settings-display-gate",
                "Display resolution and auto-fit require an attached native viewer.",
            ),
            copy(
                p,
                "settings-policy-gate",
                "Start at sign-in and background operation are not installed. Model and serial are not editable.",
            ),
        ],
    );
    let mut page = page(
        p,
        "settings-page",
        "Settings",
        "Appearance changes now. Runtime choices are local proposals only.",
    );
    if let Some(msg) = &s.settings.storage_note {
        page = page.child(copy(p, "preference-storage-status", msg.clone()).role("status"));
    }
    if s.settings.write_pending {
        page = page.child(button(
            p,
            "preference-retry",
            "Retry saving local preferences",
            None,
            |s, _| s.save_preferences(),
        ));
    }
    page.child(cols(
        cx.window_size().0 >= 720.,
        configuration(s, p),
        col().w_full().gap(12.).child(prefs).child(limits),
    ))
}

fn draft_toggle(p: Paint, peer: Peer, perm: Permission, on: bool) -> El {
    let key = match perm {
        Permission::Health => "draft-health",
        Permission::Runtime => "draft-runtime",
        Permission::Monitor => "draft-monitor",
        Permission::Reply => "draft-reply",
        Permission::Audio => "draft-audio",
        Permission::Camera => "draft-camera",
    };
    row()
        .key(key)
        .role("checkbox")
        .label(format!("Draft: {}", perm.label()))
        .checked(on)
        .focusable(true)
        .focus_ring(2., 2., p.accent)
        .w_full()
        .h(32.)
        .gap(8.)
        .px(8.)
        .items_center()
        .radius(6.)
        .hover_fill(p.t.hover)
        .on_press(move |s: &mut State| {
            s.settings.drafts.edit(peer).toggle(perm);
            s.settings.review = None;
        })
        .child(
            text(perm.label())
                .font(TextStyle::new(13., 500.))
                .color(p.t.text)
                .grow(1.)
                .a11y_hidden(),
        )
        .child(
            text(if on { "Selected" } else { "Off" })
                .font(TextStyle::new(12., 550.))
                .color(if on { p.accent } else { p.t.text_secondary })
                .a11y_hidden(),
        )
}

pub(crate) fn agents(s: &State, cx: &mut Cx<State>) -> El {
    let p = Paint::new(s.dark(cx.system_dark()));
    let peer = s.settings.peer;
    let d = s.settings.drafts.get(peer);
    let mut clients = row().role("radiogroup").label("Draft recipient").gap(6.);
    for (key, choice) in [
        ("draft-hermes", Peer::Hermes),
        ("draft-openclaw", Peer::OpenClaw),
    ] {
        clients = clients.child(button(
            p,
            key,
            choice.name(),
            Some(peer == choice),
            move |s, _| {
                s.settings.peer = choice;
                s.settings.review = None;
            },
        ));
    }
    let gate = Desktop::refusal(Capability::AgentAccess);
    let intro = card(
        p,
        "agent-access",
        "Agent access",
        vec![
            clients,
            copy(
                p,
                "agent-access-status",
                format!("{} is not linked. {}", peer.name(), gate.reason),
            ),
            copy(
                p,
                "agent-grants",
                "Effective permissions: none. Draft choices are discarded when the app closes.",
            ),
        ],
    );
    let group = |key, name, items: &[Permission]| {
        card(
            p,
            key,
            name,
            items
                .iter()
                .map(|&perm| draft_toggle(p, peer, perm, d.selected(perm)))
                .collect(),
        )
    };
    let left = col()
        .w_full()
        .gap(12.)
        .child(group("agent-runtime", "Bluebox", &PERMISSIONS[0..2]))
        .child(group("agent-messaging", "iMessage", &PERMISSIONS[2..4]))
        .child(group("agent-calls", "FaceTime", &PERMISSIONS[4..6]));
    let mut expiration = row().role("radiogroup").label("Draft expiry").gap(4.);
    for (key, name, expiry) in [
        ("expiry-disconnect", "Disconnect", Expiry::Disconnect),
        ("expiry-short", "15 min", Expiry::FifteenMinutes),
        ("expiry-long", "1 hour", Expiry::OneHour),
    ] {
        expiration = expiration.child(button(
            p,
            key,
            name,
            Some(d.expiry == expiry),
            move |s, _| {
                s.settings.drafts.edit(peer).expiry = expiry;
                s.settings.review = None;
            },
        ));
    }
    let scope = if d.conversation_placeholder {
        "One unbound conversation"
    } else {
        "No conversations"
    };
    let mut session = vec![
        copy(p, "agent-scope", format!("Draft scope: {scope}.")),
        button(
            p,
            "scope-toggle",
            if d.conversation_placeholder {
                "Clear scope"
            } else {
                "Use conversation placeholder"
            },
            None,
            move |s, _| {
                let draft = s.settings.drafts.edit(peer);
                draft.conversation_placeholder = !draft.conversation_placeholder;
                s.settings.review = None;
            },
        ),
        copy(p, "expiry-label", "Draft expiry"),
        expiration,
        copy(
            p,
            "draft-count",
            format!("{} selected for this draft. Nothing is granted.", d.count()),
        ),
    ];
    match d.review() {
        Ok(_) => session.push(button(
            p,
            "draft-review",
            "Review draft",
            None,
            move |s, _| {
                s.settings.review = s.settings.drafts.get(peer).review().ok();
            },
        )),
        Err(reason) => session.push(copy(p, "review-why", reason)),
    }
    if d != Default::default() {
        session.push(button(
            p,
            "draft-clear",
            "Clear this draft",
            None,
            move |s, _| {
                s.settings.drafts.clear(peer);
                s.settings.review = None;
            },
        ));
    }
    if let Some(review) = &s.settings.review {
        session.push(copy(p, "draft-summary", review.clone()).role("status"));
    }
    let right = card(p, "agent-session", "Scope and expiry", session);
    page(
        p,
        "agents-page",
        "Agents",
        "Plan access separately for each client. This workspace has no grant or delivery action.",
    )
    // Identify the draft recipient before any controls, including in the single-column layout.
    .child(intro)
    .child(cols(cx.window_size().0 >= 720., left, right))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};
    use std::collections::HashMap;

    // Headless snapshots of the actual pane builders. No synthetic typing/clicks,
    // host probes, saved preferences, OS window, clipboard or grant service.
    fn snapshot(
        state: State,
        pane: fn(&State, &mut Cx<State>) -> El,
        width: f32,
        dark: bool,
    ) -> HashMap<String, Option<String>> {
        let mut rt = Runtime::new(
            state,
            pane,
            (width, 1200.),
            Env {
                system_dark: dark,
                scale: 1.,
            },
        );
        rt.frame(0.);
        rt.elements()
            .into_iter()
            .filter_map(|el| el.key.map(|k| (k, el.text)))
            .collect()
    }
    fn content(t: &HashMap<String, Option<String>>, key: &str) -> String {
        t.get(key)
            .and_then(Clone::clone)
            .unwrap_or_else(|| panic!("no text for {key}"))
    }
    #[test]
    fn settings_renders_unknown_effective_state_and_conceals_proposed_ports() {
        for (width, dark) in [(372., false), (900., true)] {
            let mut s = State::default();
            s.prefs.requested = Some(RuntimeRequest {
                memory_gib: 6,
                local_port: 54321,
                peer_port: 54322,
                ..Default::default()
            });
            let ui = snapshot(s, view, width, dark);
            assert!(content(&ui, "requested-state").contains("6 GiB"));
            assert!(content(&ui, "effective-state").contains("unavailable"));
            assert!(content(&ui, "settings-gate").contains("Restart unavailable"));
            assert!(ui.contains_key("config-ports"));
            assert!(!ui.contains_key("requested-local-port"));
            assert!(!ui.contains_key("request-save"));
            assert!(
                !ui.values()
                    .flatten()
                    .any(|v| v.contains("54321") || v.contains("54322"))
            );
        }
    }
    #[test]
    fn invalid_port_edits_are_not_savable_and_failed_writes_offer_retry() {
        let mut s = State::default();
        let e = s.settings.edit(&s.prefs);
        e.peer = e.local.clone();
        s.settings.ports_visible = true;
        s.settings.write_pending = true;
        s.settings.storage_note = Some("Not saved to disk.".into());
        let ui = snapshot(s, view, 900., false);
        assert!(ui.contains_key("requested-local-port"));
        assert!(content(&ui, "request-error").contains("different ports"));
        assert!(!ui.contains_key("request-save"));
        assert!(ui.contains_key("request-undo"));
        assert!(ui.contains_key("preference-retry"));
    }
    #[test]
    fn agents_keep_effective_deny_separate_from_preview_and_reject_unscoped_messages() {
        for scoped in [false, true] {
            let mut s = State::default();
            let d = s.settings.drafts.edit(Peer::Hermes);
            d.toggle(Permission::Reply);
            d.conversation_placeholder = scoped;
            let ui = snapshot(s, agents, 900., false);
            assert!(content(&ui, "agent-grants").contains("none"));
            assert!(content(&ui, "draft-count").contains("1 selected"));
            assert_eq!(ui.contains_key("draft-review"), scoped);
            if !scoped {
                assert!(content(&ui, "review-why").contains("conversation placeholder"));
            }
            assert!(ui.contains_key("draft-clear"));
            assert!(!ui.contains_key("grant"));
        }
    }
    #[test]
    fn conceal_ends_port_and_review_disclosure_but_keeps_drafts_for_this_window() {
        let mut s = SettingsState::default();
        s.drafts.edit(Peer::OpenClaw).toggle(Permission::Audio);
        s.ports_visible = true;
        s.selection = Some(Port::Peer);
        s.review = Some("Draft only".into());
        s.conceal();
        assert!(!s.ports_visible && s.selection.is_none() && s.review.is_none());
        assert!(s.drafts.get(Peer::OpenClaw).selected(Permission::Audio));
        assert!(!s.drafts.get(Peer::Hermes).selected(Permission::Audio));
    }
}
