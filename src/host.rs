/// Reports open access for this process, not whether KVM works.
pub fn kvm() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        probe(std::path::Path::new("/dev/kvm"))
    }
    #[cfg(not(target_os = "linux"))]
    {
        "unsupported"
    }
}

#[cfg(target_os = "linux")]
fn probe(path: &std::path::Path) -> &'static str {
    classify(
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(path),
    )
}

#[cfg(target_os = "linux")]
fn classify(result: std::io::Result<std::fs::File>) -> &'static str {
    use std::io::ErrorKind;
    match result {
        Ok(_) => "accessible",
        Err(e) => match e.kind() {
            ErrorKind::PermissionDenied => "denied",
            ErrorKind::NotFound => "missing",
            _ => "unknown",
        },
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::probe;
    use std::{fs, os::unix::fs::DirBuilderExt};

    #[test]
    fn open_access_only() -> std::io::Result<()> {
        let dir = std::env::temp_dir().join(format!("kvm-test-{}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&dir)?;
        let file = dir.join("device");
        let missing = probe(&file);
        fs::write(&file, b"fixture")?;
        let accessible = probe(&file);
        let contents = fs::read(&file)?;
        fs::remove_file(&file)?;
        let denied = super::classify(Err(std::io::ErrorKind::PermissionDenied.into()));
        let unknown = probe(&dir);
        fs::remove_dir(dir)?;

        assert_eq!(missing, "missing");
        assert_eq!(accessible, "accessible");
        assert_eq!(contents, b"fixture");
        assert_eq!(denied, "denied");
        assert_eq!(unknown, "unknown");
        Ok(())
    }
}
