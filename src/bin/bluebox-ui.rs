#![forbid(unsafe_code)]

#[derive(Default)]
struct State {
    dark: Option<bool>,
    expanded: bool,
    kvm: &'static str,
}

impl State {
    fn toggle_theme(&mut self, system_dark: bool) {
        self.dark = Some(!self.dark.unwrap_or(system_dark));
    }

    fn toggle_details(&mut self) {
        self.expanded = !self.expanded;
    }
}

#[test]
fn appearance_and_disclosure_are_independent() {
    for system_dark in [true, false] {
        let mut state = State {
            kvm: "denied",
            ..State::default()
        };
        state.toggle_details();
        assert!(state.expanded);
        state.toggle_theme(system_dark);
        assert_eq!(state.dark, Some(!system_dark));
        assert!(state.expanded);
        state.toggle_details();
        assert!(!state.expanded);
        state.toggle_theme(system_dark);
        assert_eq!(state.dark, Some(system_dark));
        assert_eq!(state.kvm, "denied");
    }
}

use rune::{
    Anim, AppSpec, Cx, El, Icon, Spring, SpringPair, TextStyle, Transition, Tx, col, el, icon,
    oklch, row, text, tok,
};
use std::f32::consts::PI;

const SIZE: (f32, f32) = (372.0, 242.0);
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
static ARROW: Icon = Icon {
    name: "disclose",
    view: 16.,
    body: r#"<path d="M4 10L8 6 12 10" stroke="currentColor" fill="none" stroke-width="1.5" stroke-linejoin="round" stroke-linecap="round"/>"#,
};
static CHAT: Icon = Icon {
    name: "chat",
    view: 16.,
    body: r#"<path d="M2 13.8 3.2 10.9C-.5 7 2.3 2 8 2S16.5 7 13 10.9Q10.4 13.7 6 12.6Z" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/>"#,
};
static VIDEO: Icon = Icon {
    name: "video",
    view: 16.,
    body: r#"<path d="M3 3.5H9Q10.5 3.5 10.5 5V11Q10.5 12.5 9 12.5H3Q1.5 12.5 1.5 11V5Q1.5 3.5 3 3.5ZM10.5 7 14.5 4.5V11.5L10.5 9" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linejoin="round"/>"#,
};

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let system_dark = cx.system_dark();
    let dark = s.dark.unwrap_or(system_dark);
    let reduced = cx.is_reduced_motion();
    let motion = |seconds| {
        if reduced {
            Anim::INSTANT
        } else {
            Spring::new(seconds, 0.).into()
        }
    };
    let t = tok::theme(dark);
    let blue = oklch(if dark { 0.78 } else { 0.49 }, 0.14, 256.0);
    let small = TextStyle::new(13.0, 500.0).lh(18.0);
    let body = TextStyle::new(14.0, 500.0).lh(20.0);
    let line = || el().w_full().h(1.0).fill(t.separator);
    let action = |key: &'static str, name: &'static str, glyph: &'static Icon, flipped: bool| {
        row()
            .key(key)
            .role("button")
            .label(name)
            .focusable(true)
            .focus_ring(2., 2., blue)
            .radius(6.)
            .gap(6.)
            .h(30.)
            .items_center()
            .center()
            .hover_group()
            .hover_fill(t.hover)
            .press_fill(t.press)
            .hover_motion(motion(0.12), motion(0.16))
            .press_scale(if reduced { 1. } else { 0.96 })
            .press_motion(motion(0.09), motion(0.18))
            .child(
                text(name)
                    .font(small)
                    .color(t.text_secondary)
                    .group_color(t.text),
            )
            .child(
                icon(glyph, 15.)
                    .color(t.text_secondary)
                    .group_color(blue)
                    .a11y_hidden()
                    .icon_rotation(if flipped { PI } else { 0. })
                    .motion(Spring::new(0.24, 0.)),
            )
    };
    let fact = |name: &'static str,
                key: &'static str,
                value: &'static str,
                glyph: Option<&'static Icon>| {
        let mut r = row().w_full().h(28.).gap(8.).items_center();
        if let Some(g) = glyph {
            r = r.child(icon(g, 16.).a11y_hidden().color(t.text_secondary));
        }
        r.child(text(name).font(body).color(t.text).grow(1.))
            .child(text(value).key(key).font(small).color(t.text_secondary))
    };
    let header = row()
        .w_full()
        .items_center()
        .gap(8.)
        .child(icon(&MARK, 18.).a11y_hidden().color(blue))
        .child(
            text("Bluebox")
                .font(TextStyle::new(15., 650.))
                .color(t.text)
                .grow(1.),
        )
        .child(
            action(
                "theme",
                if dark { "Light mode" } else { "Dark mode" },
                &MODE,
                dark,
            )
            .w(108.)
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.toggle_theme(system_dark);
                // Never tween opposing foreground and background through the same gray.
                tx.color_motion(Spring::NONE);
                if reduced {
                    tx.instant();
                }
            }),
        );
    let reveal = if reduced {
        Transition::none()
    } else {
        Transition::asymmetric(
            Transition::offset(0., 5.).combined(Transition::opacity()),
            Transition::none(),
        )
        .springs(SpringPair::new(Spring::new(0.22, 0.), Spring::NONE))
    };
    let secondary = if s.expanded {
        col()
            .key("facts")
            .w_full()
            .child(fact("Runtime", "status", bluebox::STATUS, None))
            .child(fact("KVM access at launch", "kvm", s.kvm, None))
    } else {
        col().key("note").w_full().child(el().h(12.)).child(
            text("This preview only checks your computer.")
                .font(small)
                .color(t.text_secondary)
                .wrap(),
        )
    };
    let status = col()
        .w_full()
        .grow(1.)
        .child(fact("iMessage", "messages", "Not connected", Some(&CHAT)))
        .child(fact("FaceTime", "calls", "Not available", Some(&VIDEO)))
        .child(secondary.transition(reveal));
    let footer = row()
        .w_full()
        .items_center()
        .justify_between()
        .child(
            text("Service unavailable")
                .key("service")
                .font(small)
                .color(t.text_secondary),
        )
        .child(
            action(
                "details",
                if s.expanded {
                    "Hide details"
                } else {
                    "Host details"
                },
                &ARROW,
                s.expanded,
            )
            .w(112.)
            .expanded(s.expanded)
            .on_press(move |s: &mut State, tx: &mut Tx| {
                s.toggle_details();
                if reduced {
                    tx.instant();
                }
            }),
        );
    col()
        .w_full()
        .h_full()
        .fill(t.bg)
        .px(20.)
        .py(12.)
        .gap(10.)
        .child(header)
        .child(line())
        .child(status)
        .child(line())
        .child(footer)
}

fn main() {
    let init = || State {
        kvm: bluebox::host::kvm(),
        ..State::default()
    };
    rune::run(AppSpec {
        min_size: Some(SIZE),
        ..AppSpec::new("Bluebox", SIZE, init, view)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::{Env, Runtime};

    fn window(reduced: bool, scale: f32) -> Runtime<State> {
        let mut rt = Runtime::new(
            State::default(),
            view,
            SIZE,
            Env {
                system_dark: false,
                scale,
            },
        );
        rt.set_system_reduced_motion(reduced);
        rt.frame(0.0);
        rt
    }

    fn settle(rt: &mut Runtime<State>) {
        for _ in 0..60 {
            rt.frame(1.0 / 60.0);
        }
        assert!(!rt.animating());
    }

    #[test]
    fn details_reveal_moves_only_secondary_content_and_lands() {
        for scale in [1.0, 2.0] {
            let mut rt = window(false, scale);
            let fixed =
                |rt: &Runtime<State>| ["messages", "calls", "details"].map(|k| rt.find(k).unwrap());
            let anchors = fixed(&rt);
            rt.click("details");
            rt.frame(0.025);
            let detail = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("kvm"))
                .unwrap();
            assert!(
                detail.opacity > 0.0 && detail.opacity < 1.0,
                "opacity {}",
                detail.opacity
            );
            assert_eq!(fixed(&rt), anchors);
            let (x, y) = rt.find("details").unwrap();
            rt.pointer_down(x, y);
            rt.pointer_up(x, y);
            rt.frame(0.016);
            assert!(rt.find("kvm").is_none());
            settle(&mut rt);
            assert!(!rt.state.expanded);
            assert_eq!(fixed(&rt), anchors);
            assert!(!rt.elements().iter().any(|e| e.exiting));
        }
    }

    #[test]
    fn press_has_depth_unless_motion_is_reduced() {
        for reduced in [false, true] {
            let mut rt = window(reduced, 1.0);
            let (x, y) = rt.find("theme").unwrap();
            rt.pointer_move(x, y);
            rt.frame(0.016);
            rt.pointer_down(x, y);
            rt.frame(0.016);
            rt.frame(0.04);
            let button = rt
                .elements()
                .into_iter()
                .find(|e| e.key.as_deref() == Some("theme"))
                .unwrap();
            assert_eq!(button.scale < 1.0, !reduced, "scale {}", button.scale);
            rt.pointer_up(x, y);
            rt.frame(0.016);
            assert_eq!(rt.state.dark, Some(true));
            settle(&mut rt);
        }
    }

    #[test]
    fn reduced_motion_shows_details_immediately() {
        let mut rt = window(true, 1.0);
        rt.click("details");
        let detail = rt
            .elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some("kvm"))
            .unwrap();
        assert_eq!(detail.opacity, 1.0);
        assert_eq!(detail.rect, detail.target);
    }

    fn shown(rt: &Runtime<State>, key: &str) -> Option<String> {
        rt.elements()
            .into_iter()
            .find(|e| e.key.as_deref() == Some(key))?
            .text
    }

    #[test]
    fn channels_stay_visible_and_unverified_in_both_themes() {
        for system_dark in [false, true] {
            let env = Env {
                system_dark,
                scale: 1.0,
            };
            let mut rt = Runtime::new(
                State {
                    kvm: "accessible",
                    ..State::default()
                },
                view,
                SIZE,
                env,
            );
            rt.frame(0.0);
            for key in ["details", "theme", "details", "theme"] {
                assert_eq!(shown(&rt, "messages").as_deref(), Some("Not connected"));
                assert_eq!(shown(&rt, "calls").as_deref(), Some("Not available"));
                rt.click(key);
            }
        }
    }

    #[test]
    fn kvm_access_never_implies_service_readiness() {
        let env = Env {
            system_dark: false,
            scale: 2.0,
        };
        let state = State {
            kvm: "accessible",
            ..State::default()
        };
        let mut rt = Runtime::new(state, view, SIZE, env);
        rt.frame(0.0);
        assert!(rt.find("kvm").is_none());
        rt.click("details");
        assert_eq!(shown(&rt, "kvm").as_deref(), Some("accessible"));
        assert_eq!(shown(&rt, "status").as_deref(), Some("unavailable"));
        rt.click("theme");
        assert_eq!(rt.state.dark, Some(true));
        assert!(rt.find("kvm").is_some());
        assert_eq!(
            shown(&rt, "service").as_deref(),
            Some("Service unavailable")
        );
        rt.click("details");
        assert!(rt.find("kvm").is_none());
        assert_eq!(
            shown(&rt, "service").as_deref(),
            Some("Service unavailable")
        );
    }
}
