#![cfg(unix)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

#[test]
fn only_filters_both_previews_and_updates() {
    let dir = std::env::temp_dir().join(format!("bumpall-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(
        dir.join("package.json"),
        r#"{"dependencies":{"app":"1"},"devDependencies":{"@lab/tool":"1"}}"#,
    )
    .unwrap();
    let npm = dir.join("npm");
    fs::write(
        &npm,
        r#"#!/bin/sh
if [ "$1" = outdated ]; then
    for name in app @lab/tool; do
        echo "/tmp/$name:$name@1.1.0:$name@1.0.0:$name@2.0.0:${PWD##*/}"
    done
    exit 1
fi
echo "$@" > installed
"#,
    )
    .unwrap();
    fs::set_permissions(npm, fs::Permissions::from_mode(0o755)).unwrap();
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_npm-bumpall"))
            .current_dir(&dir)
            .env("PATH", &dir)
            .args(args)
            .output()
            .unwrap()
    };

    let preview = run(&["--only", "prod"]);
    assert!(
        preview.status.success(),
        "{}",
        String::from_utf8_lossy(&preview.stderr)
    );
    let text = String::from_utf8(preview.stdout).unwrap();
    assert!(text.contains("app 1.0.0"));
    assert!(!text.contains("@lab/tool"));
    assert!(!dir.join("installed").exists());

    assert!(run(&["--only", "dev", "--update"]).status.success());
    assert_eq!(
        fs::read_to_string(dir.join("installed")).unwrap().trim(),
        "i @lab/tool@1.1.0"
    );
    fs::remove_file(dir.join("installed")).unwrap();
    assert!(run(&["--only", "dev", "--include", "app", "-u"])
        .status
        .success());
    assert!(!dir.join("installed").exists());

    let all = String::from_utf8(run(&[]).stdout).unwrap();
    assert!(all.contains("app 1.0.0"));
    assert!(all.contains("@lab/tool 1.0.0"));
    fs::write(dir.join("package.json"), "{}").unwrap();
    assert!(run(&["--only", "dev", "-u"]).status.success());
    assert!(!dir.join("installed").exists());
    fs::write(dir.join("package.json"), "[]").unwrap();
    assert!(!run(&["--only", "dev", "-u"]).status.success());
    assert!(!dir.join("installed").exists());
    fs::remove_dir_all(dir).unwrap();
}
