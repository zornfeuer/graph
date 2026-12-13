#![cfg(feature = "cli")]
use std::{fs, process::Command};
#[test]
fn invalid_input_fails_without_panicking() {
    let path = std::env::temp_dir().join(format!("graph-invalid-{}.json", std::process::id()));
    for (json, message) in [
        (r#"{"tasks":[],"dependencies":[["a","b"]]}"#, "unknown key"),
        (
            r#"{"tasks":[{"key":"a","name":"X","duration":1},{"key":"a","name":"Y","duration":2}]}"#,
            "duplicate key",
        ),
        (
            r#"{"tasks":[{"key":"a","name":"X","duration":-1}]}"#,
            "invalid value",
        ),
        (
            r#"{"tasks":[{"key":"a","name":"X","duration":1}],"dependencies":[["a","a"]]}"#,
            "directed cycle",
        ),
    ] {
        fs::write(&path, json).unwrap();
        let out = Command::new(env!("CARGO_BIN_EXE_graph"))
            .arg(&path)
            .args(["csr", "plan"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
        let error = String::from_utf8(out.stderr).unwrap();
        assert!(error.contains(message), "{error}");
    }
    fs::remove_file(path).unwrap();
}
