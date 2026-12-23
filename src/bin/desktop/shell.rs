//! Native four-tab shell. The display destination does not own a guest surface.
use crate::State;
use bluebox::desktop::{Capability, Desktop, Tab};
use rune::{
    Anim, Color, Cx, El, FocusGroupAxis, Icon, Orientation, Spring, TextStyle, Transition, Tx, col,
    el, icon, oklch, row, text, tok,
};

pub(crate) const SIZE: (f32, f32) = (1000., 660.);
pub(crate) const MIN_SIZE: (f32, f32) = (372., 242.);
const HEADER: f32 = 42.;
const COMPACT_AT: f32 = 590.;
const TABS: [Tab; 4] = [Tab::Display, Tab::Info, Tab::Settings, Tab::Agents];

// Keep the mark shipped in the diagnostic preview. The HTML logo studies are not branding approval.
static MARK: Icon = Icon {
    name: "bluebox",
    view: 20.,
    body: r#"<path fill="currentColor" d="M1 5 10 0.5 19 5 10 9.5ZM1 7 9 11 9 19.5 1 15.5ZM11 11 19 7 19 15.5 11 19.5Z"/>"#,
};
static MODE: Icon = Icon {
    name: "appearance",
    view: 16.,
    body: r#"<circle cx="8" cy="8" r="6" fill="none" stroke="currentColor" stroke-width="1.5"/><path d="M8 2A6 6 0 0 0 8 14Z" fill="currentColor"/>"#,
};

// Destination and tool pictograms use the paths of the pinned resource study.
macro_rules! outline {
    ($name:ident, $id:literal, $path:literal) => {
        static $name: Icon = Icon { name: $id, view: 24.,
            body: concat!(r#"<path fill="none" stroke="currentColor" stroke-width="1.65" stroke-linejoin="round" stroke-linecap="round" d=""#, $path, r#""/>"#),
        };
    };
}
outline!(
    SCREEN,
    "display",
    "M3 3.5h18q1 0 1 1v11q0 1-1 1H3q-1 0-1-1v-11q0-1 1-1M12 17v3M7 21h10"
);
outline!(INFO, "resources", "M3 19V9m6 10V4m6 15v-7m6 7V6");
outline!(
    TUNE,
    "settings",
    "M3 6h5m4 0h9M3 12h10m4 0h4M3 18h3m4 0h11M8 6a2 2 0 1 0 4 0 2 2 0 1 0-4 0M13 12a2 2 0 1 0 4 0 2 2 0 1 0-4 0M6 18a2 2 0 1 0 4 0 2 2 0 1 0-4 0"
);
outline!(
    LINK,
    "agents",
    "m9 15 6-6m-5-2 2-2a5 5 0 0 1 7 7l-2 2m-3 3-2 2a5 5 0 0 1-7-7l2-2"
);
outline!(FIT, "fit", "M2 6v12M22 6v12M5 8h14v8H5Z");
outline!(FOCUS, "focus", "M4 9V4h5m6 0h5v5m0 6v5h-5m-6 0H4v-5");

fn tab_label(tab: Tab) -> &'static str {
    match tab {
        Tab::Display => "Display",
        Tab::Info => "Info",
        Tab::Settings => "Settings",
        Tab::Agents => "Agents",
    }
}

fn tab_key(tab: Tab) -> &'static str {
    match tab {
        Tab::Display => "tab-display",
        Tab::Info => "tab-info",
        Tab::Settings => "tab-settings",
        Tab::Agents => "tab-agents",
    }
}

fn panel_key(tab: Tab) -> &'static str {
    match tab {
        Tab::Display => "panel-display",
        Tab::Info => "panel-info",
        Tab::Settings => "panel-settings",
        Tab::Agents => "panel-agents",
    }
}

fn tab_icon(tab: Tab) -> &'static Icon {
    match tab {
        Tab::Display => &SCREEN,
        Tab::Info => &INFO,
        Tab::Settings => &TUNE,
        Tab::Agents => &LINK,
    }
}

fn action_motion(button: El, reduced: bool, theme: tok::Theme, blue: Color) -> El {
    let motion = |s| {
        if reduced {
            Anim::INSTANT
        } else {
            Spring::new(s, 0.).into()
        }
    };
    button
        .focusable(true)
        .press_on_return()
        .focus_ring(2., 1., blue)
        .radius(5.)
        .hover_fill(theme.hover)
        .press_fill(theme.press)
        .hover_motion(motion(0.12), motion(0.16))
        .press_scale(if reduced { 1. } else { 0.96 })
        .press_motion(motion(0.09), motion(0.18))
}

fn tab_bar(active: Tab, width: f32, reduced: bool, t: tok::Theme, blue: Color) -> El {
    let compact = width < COMPACT_AT;
    let mut nav = row()
        .key("workspace-tabs")
        .role("tablist")
        .label("Workspace")
        .orientation(Orientation::Horizontal)
        .focus_group()
        .focus_group_axis(FocusGroupAxis::Horizontal)
        .focus_group_wrap(true)
        .focus_follows()
        .gap(if compact { 0. } else { 3. })
        .items_center();
    for tab in TABS {
        let selected = tab == active;
        let mut face = row().h(31.).gap(6.).center();
        if !compact {
            face = face.child(
                icon(tab_icon(tab), 16.)
                    .color(if selected { blue } else { t.text_secondary })
                    .a11y_hidden(),
            );
        }
        face = face.child(
            text(tab_label(tab))
                .font(TextStyle::new(13., 500.))
                .color(if selected { t.text } else { t.text_secondary }),
        );
        let mut marker = el().w_full().h(2.).a11y_hidden();
        if selected {
            marker = marker.radius(1.).fill(blue);
        }
        let mut item = action_motion(col(), reduced, t, blue)
            .key(tab_key(tab))
            .role("tab")
            .label(tab_label(tab))
            .focus_selected(selected)
            .checked(selected)
            .px(if width < 400. {
                7.
            } else if width < 710. {
                8.
            } else {
                12.
            })
            .child(face)
            .child(marker);
        // An inaccessible parked pane is still a parked pane. Relate only to the one mounted.
        if selected {
            item = item.controls(panel_key(tab));
        }
        nav = nav.child(item.on_press(move |s: &mut State, tx: &mut Tx| {
            s.select_tab(tab);
            // No cross-fade or retained outgoing pane. Press feedback happens before activation.
            tx.instant();
        }));
    }
    nav
}

fn display() -> El {
    let ink = oklch(0.94, 0.005, 256.);
    let muted = oklch(0.75, 0.012, 256.);
    col()
        .key("display-unavailable")
        .w_full()
        .h_full()
        .min_h(0.)
        .center()
        .px(18.)
        .gap(6.)
        .fill(oklch(0.16, 0.008, 256.))
        .child(icon(&SCREEN, 25.).a11y_hidden().color(muted))
        .child(
            text("Display unavailable")
                .font(TextStyle::new(17., 610.))
                .color(ink),
        )
        .child(
            text(Desktop::refusal(Capability::Display).reason)
                .font(TextStyle::new(13., 450.))
                .color(muted)
                .wrap(),
        )
}

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
    let width = cx.window_size().0;
    let system_dark = cx.system_dark();
    let dark = s.dark(system_dark);
    let t = tok::theme(dark);
    let blue = oklch(if dark { 0.78 } else { 0.49 }, 0.14, 256.);
    let reduced = cx.is_reduced_motion();
    let active = s.desktop.tab();

    let mut brand = row()
        .grow(1.)
        .flex_basis(0.)
        .min_w(0.)
        .gap(6.)
        .items_center()
        .role("group")
        .label("Bluebox")
        .child(
            icon(&MARK, if width < COMPACT_AT { 18. } else { 21. })
                .a11y_hidden()
                .color(blue),
        );
    if width >= COMPACT_AT {
        brand = brand.child(
            text("Bluebox")
                .key("brand-name")
                .font(TextStyle::new(15., 650.))
                .color(t.text),
        );
    }

    // Symmetric wings keep navigation fixed as destination-specific tools appear/disappear.
    let mut tools = row()
        .grow(1.)
        .flex_basis(0.)
        .min_w(0.)
        .gap(2.)
        .items_center()
        .justify_end();
    if width >= COMPACT_AT {
        let theme_label = if dark { "Light mode" } else { "Dark mode" };
        tools = tools.child(
            action_motion(row(), reduced, t, blue)
                .key("theme")
                .role("button")
                .label(theme_label)
                .help(theme_label)
                .size(30., 30.)
                .center()
                .child(icon(&MODE, 16.).a11y_hidden().color(t.text_secondary))
                .on_press(move |s: &mut State, tx: &mut Tx| {
                    s.toggle_theme(system_dark);
                    tx.color_motion(Spring::NONE);
                    if reduced {
                        tx.instant();
                    }
                }),
        );
    }
    if active == Tab::Display && width >= 815. {
        for (key, glyph, label) in [
            ("fit-display", &FIT, "Fit display (unavailable)"),
            ("focus-display", &FOCUS, "Focus display (unavailable)"),
        ] {
            tools = tools.child(
                row()
                    .key(key)
                    .role("button")
                    .label(label)
                    .help("Requires a native viewer.")
                    .disabled(true)
                    .size(30., 30.)
                    .center()
                    .child(
                        icon(glyph, 16.)
                            .color(t.text_secondary)
                            .opacity(0.55)
                            .a11y_hidden(),
                    ),
            );
        }
    }

    let header = row()
        .key("workspace-header")
        .w_full()
        .h(HEADER - 1.)
        .items_center()
        .px(if width < COMPACT_AT { 6. } else { 10. })
        .fill(if dark {
            oklch(0.19, 0.004, 265.)
        } else {
            oklch(0.957, 0.005, 265.)
        })
        .child(brand)
        .child(tab_bar(active, width, reduced, t, blue))
        .child(tools);
    let body = match active {
        Tab::Display => display(),
        Tab::Info => crate::info::view(s, cx),
        Tab::Settings => crate::settings::view(s, cx),
        Tab::Agents => crate::settings::agents(s, cx),
    };
    let panel = col()
        .key(panel_key(active))
        .role("tabpanel")
        .labelled_by(tab_key(active))
        .w_full()
        .grow(1.)
        .flex_basis(0.)
        .min_h(0.)
        .transition(Transition::none())
        .child(body);
    col()
        .w_full()
        .h_full()
        .min_w(0.)
        .min_h(0.)
        .fill(t.bg)
        .child(header)
        .child(el().w_full().h(1.).fill(t.separator).a11y_hidden())
        .child(panel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Key, KeyEvent, Runtime};

    fn window(size: (f32, f32), reduced: bool) -> Runtime<State> {
        let mut rt = Runtime::new(
            State::default(),
            view,
            size,
            Env {
                system_dark: false,
                scale: 1.,
            },
        );
        rt.set_system_reduced_motion(reduced);
        rt.frame(0.);
        rt
    }

    fn key(rt: &mut Runtime<State>, key: Key) {
        rt.key(KeyEvent {
            key,
            mods: Default::default(),
        });
        rt.frame(0.);
    }

    fn only_panel(rt: &Runtime<State>, selected: Tab) {
        let elements = rt.elements();
        let panels: Vec<_> = elements.iter().filter(|e| e.role == "tabpanel").collect();
        assert_eq!(panels.len(), 1);
        assert_eq!(panels[0].key.as_deref(), Some(panel_key(selected)));
        assert!(!panels[0].exiting);
        for tab in TABS {
            let nav = elements
                .iter()
                .find(|e| e.key.as_deref() == Some(tab_key(tab)))
                .unwrap();
            assert_eq!(nav.role, "tab");
            assert_eq!(nav.accessible_name.as_deref(), Some(tab_label(tab)));
            assert_eq!(nav.item_selected, tab == selected);
        }
    }

    #[test]
    fn keyboard_roves_and_wraps_with_one_selected_panel() {
        let mut rt = window(SIZE, true);
        // Real local Rune handlers inside a memory-only runtime; no OS or guest events.
        rt.click("tab-display");
        only_panel(&rt, Tab::Display);
        for (k, tab) in [
            (Key::Right, Tab::Info),
            (Key::End, Tab::Agents),
            (Key::Right, Tab::Display),
            (Key::Left, Tab::Agents),
            (Key::Home, Tab::Display),
        ] {
            key(&mut rt, k);
            only_panel(&rt, tab);
            assert_eq!(rt.state.desktop.tab(), tab);
        }
        assert!(!rt.animating(), "no reduced-motion tab transitions remain");
    }

    #[test]
    fn display_never_offers_a_live_surface_or_action() {
        let mut rt = window(SIZE, true);
        for _ in 0..2 {
            rt.click("tab-display");
            let elems = rt.elements();
            assert!(
                elems
                    .iter()
                    .any(|e| e.text.as_deref() == Some("Display unavailable"))
            );
            for k in ["fit-display", "focus-display"] {
                let e = elems.iter().find(|e| e.key.as_deref() == Some(k)).unwrap();
                assert!(e.disabled && !e.focusable);
                assert!(e.label.as_deref().unwrap().contains("unavailable"));
            }
            rt.click("tab-agents");
            only_panel(&rt, Tab::Agents);
            assert!(rt.find("display-unavailable").is_none());
            assert!(rt.find("fit-display").is_none());
            assert!(rt.find("focus-display").is_none());
        }
    }

    #[test]
    fn compact_header_removes_decoration_not_tab_names() {
        let mut rt = window(SIZE, true);
        rt.click("tab-display");
        for w in [372., 390., 589., 590., 710., 816., 1200., 372.] {
            rt.set_viewport((w, 400.), 1.);
            rt.frame(0.);
            let nodes = rt.elements();
            let mut prev_end = 0.;
            for tab in TABS {
                let e = nodes
                    .iter()
                    .find(|e| e.key.as_deref() == Some(tab_key(tab)))
                    .unwrap();
                let [x, y, width, h] = e.rect;
                assert!(
                    x >= prev_end - 0.5
                        && x + width <= w + 0.5
                        && width >= 34.
                        && h >= 28.
                        && y >= 0.,
                    "{w}: {} has {:?}",
                    tab_label(tab),
                    e.rect
                );
                prev_end = x + width;
            }
            assert_eq!(rt.find("brand-name").is_some(), w >= COMPACT_AT);
            assert_eq!(rt.find("theme").is_some(), w >= COMPACT_AT);
        }
    }
}
