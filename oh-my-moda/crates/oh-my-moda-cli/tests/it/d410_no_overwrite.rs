//! D-410：目標檔解析失敗、頂層不是物件時，寫入指令回錯誤且不寫入；不存在或全空白照常建立。
//! 隔離 HOME、假內容；不需要模型。
#![cfg(target_os = "linux")]

use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

const MARK: &str = "FAKE-MARK";
const BROKEN: [&str; 2] = [r#"{"KEEP":"FAKE-MARK",}"#, r#"["KEEP","FAKE-MARK"]"#];

struct Sandbox(tempfile::TempDir);

impl Sandbox {
    fn new() -> Self {
        let root = tempfile::Builder::new().prefix("ommd-d410-").tempdir().unwrap();
        for dir in ["home/.ommd", "home/.claude", "home/.codex", "home/.moda", "proj/.claude", "tmp"] {
            std::fs::create_dir_all(root.path().join(dir)).unwrap();
        }
        std::fs::write(root.path().join("home/.codex/config.toml"), "model = \"stub\"\n").unwrap();
        std::fs::write(root.path().join("managed.json"), "{}").unwrap();
        Self(root)
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.0.path().canonicalize().unwrap().join(rel)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_ommd"))
            .current_dir(self.path("proj"))
            .env_clear()
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.path("home"))
            .env("OMMD_TMPDIR", self.path("tmp"))
            .env("OMMD_MANAGED_SETTINGS_FILE", self.path("managed.json"))
            .env("OMMD_BASE_URL", "http://127.0.0.1:1")
            .env("OMMD_AUTH_TOKEN", "test-fake-token")
            .env("OMMD_MODEL", "stub")
            .env("OMMD_TRUST_WORKSPACE", "1")
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }
}

#[derive(Clone, Copy, Debug)]
enum Case {
    OutputStyle,
    Import,
    AcceptProgram,
    McpLogout,
}

const CASES: [Case; 4] = [Case::OutputStyle, Case::Import, Case::AcceptProgram, Case::McpLogout];

impl Case {
    fn target(self) -> &'static str {
        match self {
            Case::OutputStyle => "proj/.claude/settings.local.json",
            Case::Import => "proj/.claude/settings.json",
            Case::AcceptProgram => "home/.moda/accepted-programs.json",
            Case::McpLogout => "home/.claude/mcp-credentials.json",
        }
    }

    /// 合法且帶有應保留內容的檔。
    fn valid(self) -> &'static str {
        match self {
            Case::OutputStyle | Case::Import => r#"{"KEEP":"FAKE-MARK"}"#,
            Case::AcceptProgram => {
                r#"{"programs":[{"path":"FAKE-MARK","canonical_path":"/FAKE-MARK","hash":"0","size":1,"accepted_at":"2027-01-01T00:00:00.000Z"}]}"#
            }
            Case::McpLogout => r#"{"KEEP":"FAKE-MARK","srv":"fake-token"}"#,
        }
    }

    /// 在目標檔為合法內容時決定參數（`import` 的 digest 要先取得）。
    fn args(self, sb: &Sandbox) -> Vec<String> {
        let args: &[&str] = match self {
            Case::OutputStyle => &["-p", "/output-style Explanatory"],
            Case::AcceptProgram => &["accept-program", "/bin/true"],
            Case::McpLogout => &["mcp", "logout", "srv"],
            Case::Import => {
                let out = sb.run(&["import", "codex", "--dry-run"]);
                let text = String::from_utf8_lossy(&out.stdout).into_owned();
                let digest = text.split(|c: char| !c.is_ascii_hexdigit()).find(|w| w.len() == 64);
                let digest = digest.unwrap_or_else(|| panic!("沒有 digest：{text}"));
                return vec!["import".into(), "codex".into(), format!("--yes={digest}")];
            }
        };
        args.iter().map(|a| a.to_string()).collect()
    }

    /// 以合法檔取得參數後，把目標檔換成 `content`（`None`＝刪除）再執行。
    fn run_on(self, content: Option<&str>) -> (Sandbox, Output) {
        let sb = Sandbox::new();
        let target = sb.path(self.target());
        std::fs::write(&target, self.valid()).unwrap();
        let args = self.args(&sb);
        match content {
            Some(content) => std::fs::write(&target, content).unwrap(),
            None => std::fs::remove_file(&target).unwrap(),
        }
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = sb.run(&args);
        (sb, out)
    }
}

fn shown(out: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr))
}

#[test]
fn broken_files_are_not_overwritten() {
    for case in CASES {
        for content in BROKEN {
            let (sb, out) = case.run_on(Some(content));
            assert!(!out.status.success(), "{case:?} {content}: {}", shown(&out));
            assert_eq!(std::fs::read_to_string(sb.path(case.target())).unwrap(), content, "{case:?}");
            assert!(!shown(&out).contains(MARK), "{case:?}: {}", shown(&out));
        }
    }
}

#[test]
fn valid_files_are_written_and_keep_their_content() {
    for case in CASES {
        let (sb, out) = case.run_on(Some(case.valid()));
        assert!(out.status.success(), "{case:?}: {}", shown(&out));
        let after = std::fs::read_to_string(sb.path(case.target())).unwrap();
        assert!(after != case.valid() && after.contains(MARK), "{case:?}: {after}");
    }
}

#[test]
fn missing_and_blank_files_are_created() {
    for case in CASES {
        for content in [None, Some(" \n")] {
            let (sb, out) = case.run_on(content);
            assert!(out.status.success(), "{case:?} {content:?}: {}", shown(&out));
            // 專案沒有任何設定檔時，import 寫到使用者層。
            let target = match (case, content) {
                (Case::Import, None) => "home/.ommd/settings.json",
                _ => case.target(),
            };
            let after = std::fs::read_to_string(sb.path(target)).unwrap();
            assert!(after.trim_start().starts_with('{'), "{case:?} {content:?}: {after}");
        }
    }
}

#[test]
fn import_dry_run_reports_a_broken_target() {
    let sb = Sandbox::new();
    std::fs::write(sb.path(Case::Import.target()), BROKEN[0]).unwrap();
    let out = sb.run(&["import", "codex", "--dry-run"]);
    assert!(!out.status.success(), "{}", shown(&out));
}

#[test]
fn output_style_does_not_write_through_a_link() {
    let sb = Sandbox::new();
    std::fs::write(sb.path("proj/victim.json"), "{}").unwrap();
    std::os::unix::fs::symlink(sb.path("proj/victim.json"), sb.path(Case::OutputStyle.target())).unwrap();
    let out = sb.run(&["-p", "/output-style Explanatory"]);
    assert!(!out.status.success(), "{}", shown(&out));
    assert_eq!(std::fs::read_to_string(sb.path("proj/victim.json")).unwrap(), "{}");
}

#[test]
fn import_writes_through_a_link_and_keeps_it() {
    let sb = Sandbox::new();
    let (link, real) = (sb.path(Case::Import.target()), sb.path("proj/dotfiles.json"));
    std::fs::write(&real, Case::Import.valid()).unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let args = Case::Import.args(&sb);
    // `args` 取 digest 時不寫入，連結與內容照舊。
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let out = sb.run(&args);
    assert!(out.status.success(), "{}", shown(&out));
    assert!(std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    let after = std::fs::read_to_string(&real).unwrap();
    assert!(after.contains(MARK) && after.contains("stub"), "{after}");
}

/// 原地寫入：inode 不變。`accept-program` 原本就是改名寫入，不在此項。
#[test]
fn existing_files_are_written_in_place() {
    use std::os::unix::fs::MetadataExt;
    for case in [Case::OutputStyle, Case::Import, Case::McpLogout] {
        let sb = Sandbox::new();
        let target = sb.path(case.target());
        std::fs::write(&target, case.valid()).unwrap();
        let args = case.args(&sb);
        let inode = std::fs::metadata(&target).unwrap().ino();
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        let out = sb.run(&args);
        assert!(out.status.success(), "{case:?}: {}", shown(&out));
        assert_eq!(std::fs::metadata(&target).unwrap().ino(), inode, "{case:?}");
    }
}
