#![forbid(unsafe_code)]

mod args;
use args::Command::*;
use bluebox::{STATUS, host};
use std::{env, process::ExitCode};

const USAGE: &str = "Usage: bluebox status|doctor|setup-status [--json]";

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();
    match args::parse(&args) {
        Some(Status(true)) => {
            println!(r#"{{"version":1,"runtime":"{STATUS}","messaging":"unknown"}}"#)
        }
        Some(Status(false)) => println!("Runtime: {STATUS}\niMessage: unknown"),
        Some(Doctor(true)) => println!(r#"{{"version":1,"kvm":"{}"}}"#, host::kvm()),
        Some(Doctor(false)) => println!(
            "KVM access: {}\nDevice access alone does not establish guest support.",
            host::kvm()
        ),
        // This build has no approved route. Do not probe devices, accounts or a guest.
        Some(SetupStatus(true)) => println!(
            r#"{{"version":1,"state":"blocked","reason":"platform_not_authorized","actor":"operator","next":"stop","generation":null,"evidence_expires_at":null}}"#
        ),
        Some(SetupStatus(false)) => {
            println!("Stop: this preview has no authorized setup route. Nothing was downloaded.")
        }
        Some(Help) => println!("{USAGE}"),
        None => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
