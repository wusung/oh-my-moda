//! D-445：`plugin install` 來源最後一段為 `..` 時入口拒絕（結束碼 1，不 clone、不下載、不搬檔、不寫 registry）。
//! `.`、`./x`、`../x` 維持現行行為。全程沙盒：假 HOME、不連外網。

use assert_cmd::Command;
use serde_json::json;
use std::fs;
use std::path::Path;

/// `ommd plugin install <spec>`，工作目錄為 cwd，假 HOME 為 home，回傳 (結束碼, stdout, stderr)。
fn run_install(home: &Path, cwd: &Path, spec: &str) -> (Option<i32>, String, String) {
    let out = Command::cargo_bin("ommd")
        .unwrap()
        .env("HOME", home)
        .env_remove("OMMD_SETTINGS_FILE")
        .current_dir(cwd)
        .args(["plugin", "install", spec])
        .output()
        .unwrap();
    (
        out.status.code(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// 安裝用的假外掛目錄（含 .claude-plugin/plugin.json 與 skills）。
fn make_plugin(dir: &Path, name: &str) {
    fs::create_dir_all(dir.join(".claude-plugin")).unwrap();
    fs::write(
        dir.join(".claude-plugin/plugin.json"),
        json!({"name": name}).to_string(),
    )
    .unwrap();
    fs::create_dir_all(dir.join("skills/s")).unwrap();
    fs::write(dir.join("skills/s/SKILL.md"), "---\nname: s\ndescription: d\n---\nbody\n").unwrap();
}

/// 獨立沙盒：home 與 work/plugins（p、a、x 三個可安裝外掛，other 為純子目錄）。
fn sandbox() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let home = root.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let work = root.path().join("work");
    fs::create_dir_all(&work).unwrap();
    let plugins = work.join("plugins");
    make_plugin(&plugins, "plugins");
    make_plugin(&plugins.join("a"), "a");
    make_plugin(&plugins.join("x"), "x");
    fs::create_dir_all(plugins.join("other")).unwrap();
    (root, home, plugins)
}

fn registry(home: &Path) -> String {
    fs::read_to_string(home.join(".ommd/plugins/registry.json")).unwrap_or_default()
}

/// 拒絕：exit 1、stderr 含 PLG_INSTALL_NAME、registry 不變。
#[test]
fn d445_dotdot_sources_are_rejected_at_entry() {
    for spec in ["..", "a/..", "../..", "../"] {
        let (_root, home, plugins) = sandbox();
        let before = registry(&home);
        let (code, _, stderr) = run_install(&home, &plugins, spec);
        assert_eq!(code, Some(1), "{}：{}", spec, stderr);
        assert!(
            stderr.contains("PLG_INSTALL_NAME"),
            "{} 應以 PLG_INSTALL_NAME 拒絕：{}",
            spec,
            stderr
        );
        assert_eq!(registry(&home), before, "{}：registry 不得變動", spec);
    }
}

/// 對照：`.`、`a`、`../x`、`./x` 安裝成功、registry 登記。
#[test]
fn d445_dot_and_relative_sources_install_normally() {
    let cases: &[(&str, &str)] = &[(".", "plugins"), ("a", "a"), ("../x", "x"), ("./x", "x")];
    for (spec, want_name) in cases {
        let (_root, home, plugins) = sandbox();
        let cwd = if *spec == "../x" { plugins.join("other") } else { plugins.to_path_buf() };
        let (code, _, stderr) = run_install(&home, &cwd, spec);
        assert_eq!(code, Some(0), "{}：{}", spec, stderr);
        assert!(
            registry(&home).contains(&format!("\"{}\"", want_name)),
            "{}：registry 應登記 {}：{}",
            spec,
            want_name,
            registry(&home)
        );
    }
}
