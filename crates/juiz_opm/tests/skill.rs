// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (c) ysuga

//! The Claude skill (decision 0020): its examples pass `check` in the canonical form, and its
//! files are in the shape a skill needs.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn skill() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../skills/juiz-opm")
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_juiz_opm"))
        .args(args)
        .current_dir(skill())
        .output()
        .unwrap()
}

fn examples() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(skill().join("examples"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".opl"))
        .map(|n| format!("examples/{n}"))
        .collect();
    v.sort();
    assert!(!v.is_empty());
    v
}

#[test]
fn examples_check_and_are_canonical() {
    for f in examples() {
        let o = run(&["check", &f]);
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(o.status.success() && !err.contains("error["), "{f}: {err}");
        let o = run(&["opl", "fmt", "--check", &f]);
        assert!(
            o.status.success(),
            "{f}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let o = run(&["to-conf", &f]);
        assert!(
            o.status.success(),
            "{f}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
    }
}

#[test]
fn front_matter_and_local_links() {
    let md = std::fs::read_to_string(skill().join("SKILL.md")).unwrap();
    let front = md
        .strip_prefix("---\n")
        .unwrap()
        .split("\n---\n")
        .next()
        .unwrap();
    assert!(front.lines().any(|l| l == "name: juiz-opm"));
    let desc = front
        .lines()
        .find_map(|l| l.strip_prefix("description: "))
        .unwrap();
    assert!(!desc.is_empty() && desc.len() <= 1024 && !desc.contains('<'));
    // every relative link in the skill points at a file in the skill
    for name in ["SKILL.md", "references/juiz-opl.md"] {
        let text = std::fs::read_to_string(skill().join(name)).unwrap();
        let base = skill().join(name).parent().unwrap().to_path_buf();
        for part in text.split("](").skip(1) {
            let target = part.split(')').next().unwrap();
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            assert!(base.join(target).exists(), "{name}: broken link {target}");
        }
    }
}

#[test]
fn plugin_version_follows_the_workspace() {
    let root = skill().join("../..");
    let plugin = std::fs::read_to_string(root.join(".claude-plugin/plugin.json")).unwrap();
    let v: serde_json::Value = serde_json::from_str(&plugin).unwrap();
    assert_eq!(v["name"], "juiz-opm");
    assert_eq!(v["version"], env!("CARGO_PKG_VERSION"));
    let market = std::fs::read_to_string(root.join(".claude-plugin/marketplace.json")).unwrap();
    let m: serde_json::Value = serde_json::from_str(&market).unwrap();
    assert_eq!(m["plugins"][0]["name"], "juiz-opm");
}
