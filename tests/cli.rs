use std::process::{Command, Output};

fn bluebox(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bluebox"))
        .args(args)
        .env_clear()
        .env("BLUEBOX_TOKEN", "synthetic-canary")
        .output()
        .expect("run bluebox")
}

#[test]
fn status_reports_unavailable_runtime_and_unknown_messaging() {
    let out = bluebox(&["status", "--json"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stderr.is_empty());
    let json = out.stdout.strip_suffix(b"\n").unwrap_or(&out.stdout);
    assert!(json == br#"{"version":1,"runtime":"unavailable","messaging":"unknown"}"#);
}

#[test]
fn doctor_reports_observations_not_eligibility() {
    let out = bluebox(&["doctor", "--json"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stderr.is_empty());
    assert!(
        ["accessible", "missing", "denied", "unknown", "unsupported"]
            .iter()
            .any(
                |value| out.stdout == format!("{{\"version\":1,\"kvm\":\"{value}\"}}\n").as_bytes()
            )
    );
}

#[test]
fn help_and_mutation_are_distinct() {
    let help = bluebox(&["--help"]);
    assert!(help.status.success() && help.stdout.starts_with(b"Usage: ") && help.stderr.is_empty());
    for verb in ["start", "stop", "restart", "imsg"] {
        let rejected = bluebox(&[verb]);
        assert_eq!(rejected.status.code(), Some(2));
        assert!(rejected.stdout.is_empty());
    }
}

#[test]
fn unsupported_command_does_not_echo_arguments() {
    let args = ["unsupported-canary", "argument-canary"];
    let out = bluebox(&args);
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&out.stderr);
    for arg in args {
        assert!(!stderr.contains(arg));
    }
}
