//! Product contract: a host diagnostic is never a grant of guest access.
use bluebox::desktop::{Capability, Desktop, Tab};

#[test]
fn access_and_navigation_cannot_elevate_capabilities() {
    for kvm in ["accessible", "denied", "missing", "unknown", "unsupported"] {
        let mut desktop = Desktop::with_kvm(kvm);
        for tab in [Tab::Display, Tab::Agents, Tab::Settings, Tab::Info] {
            desktop.select(tab);
            assert_eq!(desktop.tab(), tab);
            assert_eq!(desktop.kvm(), kvm);
            assert_eq!(desktop.service_status(), bluebox::STATUS);
            assert_eq!(desktop.messaging_status(), "unknown");
            for capability in [
                Capability::Display,
                Capability::RuntimeManagement,
                Capability::Messaging,
                Capability::Calls,
                Capability::AgentAccess,
            ] {
                let refusal = Desktop::refusal(capability);
                assert!(!refusal.code.is_empty() && !refusal.reason.is_empty());
            }
        }
    }
}

#[test]
fn shared_setup_refusal_matches_the_real_cli_boundary() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_bluebox"))
        .args(["setup-status", "--json"])
        .output()
        .unwrap();
    let status = String::from_utf8(output.stdout).unwrap();
    assert!(output.status.success());
    assert!(status.contains(&format!(
        r#""reason":"{}""#,
        Desktop::refusal(Capability::RuntimeManagement).code
    )));
    assert!(status.contains(r#""next":"stop""#));
}
