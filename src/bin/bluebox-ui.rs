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

const SIZE: (f32, f32) = (400.0, 284.0);

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let system_dark = cx.system_dark();
    let dark = s.dark.unwrap_or(system_dark);
    let t = tok::theme(dark);
    let blue = oklch(if dark { 0.78 } else { 0.49 }, 0.14, 256.0);
    let label = TextStyle::new(13.0, 550.0).lh(18.0);

    let appearance = row()
        .key("theme")
        .role("switch")
        .label("Dark mode")
        .checked(dark)
        .focusable(true)
        .focus_ring(2.0, 3.0, blue)
        .h(28.0)
        .items_center()
        .gap(8.0)
        .on_press(move |s: &mut State| s.toggle_theme(system_dark))
        .child(text("Dark mode").font(label).color(t.text_secondary))
        .child(
            el().size(34.0, 20.0)
                .radius(10.0)
                .fill(if dark {
                    tok::accent(0, true)
                } else {
                    t.control_off
                })
                .child(
                    el().size(16.0, 16.0)
                        .radius(8.0)
                        .fill(t.knob)
                        .absolute(if dark { 16.0 } else { 2.0 }, 2.0),
                ),
        );
    let header = row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(
            el().size(20.0, 20.0)
                .radius(6.0)
                .fill(blue)
                .center()
                .child(el().size(10.0, 10.0).radius(3.0).border(2.0, t.bg)),
        )
        .child(
            text("Bluebox")
                .font(TextStyle::new(15.0, 650.0))
                .color(t.text)
                .grow(1.0),
        )
        .child(appearance);

    let summary = col()
        .w_full()
        .gap(4.0)
        .child(
            row()
                .items_center()
                .gap(8.0)
                .child(
                    el().size(12.0, 12.0)
                        .radius(6.0)
                        .border(3.0, tok::accent(3, dark)),
                )
                .child(
                    text("Service unavailable")
                        .key("service")
                        .font(TextStyle::new(22.0, 600.0).lh(28.0))
                        .color(t.text),
                ),
        )
        .child(
            text("This preview can’t send or receive messages.")
                .font(TextStyle::new(14.0, 400.0).lh(20.0))
                .color(t.text_secondary)
                .wrap(),
        );

    let disclosure = row()
        .key("details")
        .role("button")
        .label("Host details")
        .expanded(s.expanded)
        .focusable(true)
        .focus_ring(2.0, 2.0, blue)
        .w_full()
        .h(44.0)
        .px(16.0)
        .items_center()
        .justify_between()
        .radius(12.0)
        .hover_fill(t.hover)
        .on_press(State::toggle_details)
        .child(text("Host details").font(label).color(t.text))
        .child(
            text(if s.expanded { "Hide" } else { "Show" })
                .font(label)
                .color(blue),
        );
    let mut details = col()
        .w_full()
        .radius(12.0)
        .fill(t.card)
        .border(1.0, t.card_border)
        .child(disclosure);
    if s.expanded {
        let fact = |name: &'static str, key: &'static str, value: &'static str| {
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(text(name).font(tok::type_::BODY).color(t.text_secondary))
                .child(text(value).key(key).font(label).color(t.text))
        };
        details = details.child(el().w_full().h(1.0).fill(t.separator)).child(
            col()
                .w_full()
                .px(16.0)
                .py(12.0)
                .gap(8.0)
                .child(fact("KVM access at launch", "kvm", s.kvm))
                .child(fact("Runtime", "status", bluebox::STATUS)),
        );
    }

    col()
        .w_full()
        .h_full()
        .px(24.0)
        .py(24.0)
        .gap(20.0)
        .fill(t.bg)
        .child(header)
        .child(summary)
        .child(details)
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
