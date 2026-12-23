#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Status(bool),
    Doctor(bool),
    SetupStatus(bool),
    Help,
}

/// Parse arguments after the binary name. The boolean selects JSON output.
pub fn parse(args: &[String]) -> Option<Command> {
    let (verb, json) = match args {
        [verb] => (verb, false),
        [verb, flag] if flag == "--json" => (verb, true),
        _ => return None,
    };
    match verb.as_str() {
        "status" => Some(Command::Status(json)),
        "setup-status" => Some(Command::SetupStatus(json)),
        "doctor" => Some(Command::Doctor(json)),
        "help" | "--help" if !json => Some(Command::Help),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Command::*, parse};

    #[test]
    fn accepts_read_only_forms() {
        assert_eq!(parse(&["status".into()]), Some(Status(false)));
        assert_eq!(
            parse(&["status".into(), "--json".into()]),
            Some(Status(true))
        );
        assert_eq!(parse(&["doctor".into()]), Some(Doctor(false)));
        assert_eq!(
            parse(&["doctor".into(), "--json".into()]),
            Some(Doctor(true))
        );
        assert_eq!(parse(&["help".into()]), Some(Help));
        assert_eq!(parse(&["--help".into()]), Some(Help));
    }

    #[test]
    fn rejects_missing_unknown_or_extra_arguments() {
        for words in [
            &[][..],
            &[""],
            &["start"],
            &["Status"],
            &["-h"],
            &["--json"],
            &["--json", "status"],
            &["status", "status"],
            &["doctor", "--fix"],
            &["help", "--json"],
            &["--help", "doctor"],
            &["status", "--json", "--json"],
        ] {
            let args: Vec<_> = words.iter().map(|word| word.to_string()).collect();
            assert_eq!(parse(&args), None);
        }
    }
}
