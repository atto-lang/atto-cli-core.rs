use atto_cli_core::{dispatch::*, manifest::*};
use std::io::ErrorKind;

const BUILD: &str = include_str!("fixtures/atto-build.toml");

#[test]
fn legacy_manifest_and_target_projection() {
    let m = CliManifest::parse(BUILD).unwrap();
    assert_eq!(m.package.name, "atto-build");
    assert_eq!(m.project_zed(ExecutableTarget::Unix).unwrap().bin["atto-build"], "bin/atto-build");
    assert_eq!(m.project_zed(ExecutableTarget::Windows).unwrap().bin["atto-build"], "bin/atto-build.exe");
    let legacy = BUILD.replace("schema_version = \"1\"\n", "").replace("kind = \"cli\"\n", "");
    assert!(CliManifest::parse(&legacy).is_ok());
}

#[test]
fn malformed_identity_and_unknown_keys_rejected() {
    for replacement in ["", "../x", "Atto", "a/b", "a\\b", "a b", "-a", "é"] {
        let input = BUILD.replace("name = \"atto-build\"", &format!("name = {replacement:?}"));
        assert!(CliManifest::parse(&input).is_err(), "{replacement:?}");
    }
    for input in [
        BUILD.replace("schema_version = \"1\"", "schema_version = \"2\""),
        BUILD.replace("kind = \"cli\"", "kind = \"app\""),
        BUILD.replace("version = \"0.1.0\"", "version = \"latest\""),
        BUILD.replace("github.com/atto-lang/", "github.com/other/"),
        BUILD.replace("vcs = \"git\"", "vcs = \"svn\""),
        format!("{BUILD}\nunknown = true\n"),
        format!("{BUILD}\nname = \"duplicate\"\n"),
        BUILD.replace("[cli]", "[missing]"),
    ] {
        assert!(CliManifest::parse(&input).is_err(), "{input}");
    }
}

#[test]
fn local_manifest_exclusivity() {
    use std::{fs, time::{SystemTime, UNIX_EPOCH}};
    let dir = std::env::temp_dir().join(format!("atto-cli-contract-{}-{}", std::process::id(), SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()));
    fs::create_dir(&dir).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); } }
    let _cleanup = Cleanup(dir.clone());
    let path = dir.join(".atto.cli.toml");
    fs::write(&path, BUILD).unwrap();
    assert!(CliManifest::read(&path).is_ok());
    for conflicting in [".atto.toml", ".atto.pkg.toml"] {
        fs::write(dir.join(conflicting), "").unwrap();
        assert_eq!(CliManifest::read(&path), Err(ManifestError::Ambiguous));
        fs::remove_file(dir.join(conflicting)).unwrap();
    }
    assert_eq!(CliManifest::read(&dir.join("wrong.toml")), Err(ManifestError::Filename));
}

#[test]
fn exhaust_dispatch_decision_matrix() {
    use OverrideState::*;
    use Rejection::*;
    use Selection::*;
    let rows = [
        (false, Absent, false, Ok(Local)),
        (false, Absent, true, Ok(Managed)),
        (false, Empty, false, Err(EmptyOverride)),
        (false, Empty, true, Err(EmptyOverride)),
        (false, Configured, false, Ok(Explicit)),
        (false, Configured, true, Ok(Explicit)),
        (true, Absent, false, Err(Recursive)),
        (true, Absent, true, Err(Recursive)),
        (true, Empty, false, Err(Recursive)),
        (true, Empty, true, Err(Recursive)),
        (true, Configured, false, Err(Recursive)),
        (true, Configured, true, Err(Recursive)),
    ];
    for (recursive, configured, managed, expected) in rows {
        assert_eq!(select(recursive, configured, managed), expected);
    }
}

#[test]
fn fallback_and_exit_preserve_failure() {
    for selection in [Selection::Explicit, Selection::Managed, Selection::Local] {
        for kind in [ErrorKind::NotFound, ErrorKind::PermissionDenied, ErrorKind::InvalidData, ErrorKind::Other] {
            assert_eq!(retry_local(selection, kind), selection == Selection::Local && kind == ErrorKind::NotFound);
        }
    }
    for code in -1024..=1024 {
        assert_eq!(extension_exit_code(Some(code)) == 0, code == 0);
    }
    assert_eq!(extension_exit_code(None), 2);
    assert_eq!(extension_exit_code(Some(255)), 255);
    assert_eq!(extension_exit_code(Some(i32::MAX)), 255);
    assert_eq!(extension_exit_code(Some(i32::MIN)), 1);
}
