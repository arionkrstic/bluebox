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

use rune::{AppSpec, Cx, El, TextStyle, col, el, oklch, row, text, tok};

const SIZE: (f32, f32) = (372.0, 242.0);

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let system_dark = cx.system_dark();
    let dark = s.dark.unwrap_or(system_dark);
    let t = tok::theme(dark);
    let blue = oklch(if dark { 0.78 } else { 0.49 }, 0.14, 256.0);
    let small = TextStyle::new(13.0, 500.0).lh(18.0);
    let body = TextStyle::new(14.0, 500.0).lh(20.0);
    let line = || el().w_full().h(1.0).fill(t.separator);
    let action = |key: &'static str, name: &'static str| {
        row()
            .key(key)
            .role("button")
            .label(name)
            .focusable(true)
            .focus_ring(2.0, 2.0, blue)
            .radius(4.0)
            .px(6.0)
            .h(30.0)
            .items_center()
            .hover_fill(t.hover)
            .child(text(name).font(small).color(t.text_secondary))
    };
    let fact = |name: &'static str, key: &'static str, value: &'static str| {
        row()
            .w_full()
            .h(28.0)
            .items_center()
            .justify_between()
            .child(text(name).font(body).color(t.text))
            .child(text(value).key(key).font(small).color(t.text_secondary))
    };
    let header = row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(el().size(14.0, 14.0).border(3.0, blue).radius(2.0))
        .child(
            text("Bluebox")
                .font(TextStyle::new(15.0, 650.0))
                .color(t.text)
                .grow(1.0),
        )
        .child(
            action("theme", if dark { "Light mode" } else { "Dark mode" })
                .on_press(move |s: &mut State| s.toggle_theme(system_dark)),
        );
    let mut status = col()
        .w_full()
        .grow(1.0)
        .child(fact("iMessage", "messages", "Not connected"))
        .child(fact("FaceTime", "calls", "Not available"));
    if s.expanded {
        status = status
            .child(fact("Runtime", "status", bluebox::STATUS))
            .child(fact("KVM access at launch", "kvm", s.kvm));
    } else {
        status = status.child(el().h(12.0)).child(
            text("This preview only checks your computer.")
                .font(small)
                .color(t.text_secondary)
                .wrap(),
        );
    }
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
            )
            .expanded(s.expanded)
            .on_press(State::toggle_details),
        );
    col()
        .w_full()
        .h_full()
        .fill(t.bg)
        .px(20.0)
        .py(12.0)
        .gap(10.0)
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
