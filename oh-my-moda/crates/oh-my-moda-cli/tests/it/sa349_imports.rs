//! SA-349（REQ-312）：指示檔的 `@路徑` 匯入。以送給模型的請求判斷。
//!
//! 語法、層數、類型等規則的窮舉在 agent 的 `claude_md::imports` 單元測試。
#![cfg(unix)]

use crate::d114_support::{Run, Sandbox};
use serde_json::json;
use std::os::unix::fs::{symlink, PermissionsExt};

const PROMPT: &str = "SA349-PROMPT";

/// 已信任的 `proj`；寫入 `files`。
fn sandbox(files: &[(&str, &str)]) -> Sandbox {
    let sb = Sandbox::new();
    sb.trust(&["proj"]);
    std::fs::create_dir_all(sb.path("proj/.git")).unwrap();
    files.iter().for_each(|(path, text)| sb.write(path, text));
    sb
}

/// 執行 `ommd -p`，回傳送給模型的請求與執行結果。
#[track_caller]
fn print(sb: &Sandbox, args: &[&str]) -> (String, Run) {
    let run = sb.run(&[&["-p", PROMPT], args].concat());
    assert_eq!(run.code, Some(0), "{args:?}：{}", run.stderr);
    let sent = sb.requests().into_iter().filter(|r| r.starts_with("POST ")).collect::<Vec<_>>().join("\n");
    assert!(sent.contains(PROMPT), "{sent}");
    (sent, run)
}

/// stderr 中關於匯入的警告。
fn warnings(run: &Run) -> Vec<&str> {
    run.stderr.lines().filter(|line| line.contains("was not loaded")).collect()
}

/// AC-312-01、06：匯入的內容送給模型，緊接在自己的上層檔案之後；恢復會話時相同。
#[test]
fn sa349_imports_reach_the_model_in_order() {
    let sb = sandbox(&[
        ("home/.claude/AGENTS.md", "USER-TOP @u.md"),
        ("home/.claude/u.md", "USER-IMPORT"),
        ("proj/AGENTS.md", "PROJ-TOP @c1.md"),
        ("proj/c1.md", "PROJ-IMPORT"),
        ("proj/AGENTS.local.md", "LOCAL-TOP"),
    ]);
    let (sent, run) = print(&sb, &[]);
    let order = ["USER-TOP @u.md", "USER-IMPORT", "PROJ-TOP @c1.md", "PROJ-IMPORT", "LOCAL-TOP"];
    let found: Vec<usize> = order.iter().map(|text| sent.find(text).unwrap_or_else(|| panic!("沒有 {text}：{sent}"))).collect();
    assert!(found.is_sorted(), "{found:?}");
    assert!(sent.contains(&format!("<!-- project import: {} -->", sb.path("proj/c1.md").display())), "{sent}");
    assert_eq!(warnings(&run), Vec::<&str>::new());

    let before = sent.matches("PROJ-IMPORT").count();
    let (resumed, _) = print(&sb, &["--continue"]);
    assert!(resumed.matches("PROJ-IMPORT").count() > before, "恢復的會話也要有匯入內容");
}

/// AC-312-09：`Read` 的 deny 規則，含指向它的連結。
#[test]
fn sa349_read_deny_rules_apply() {
    for denied in [false, true] {
        for target in ["c1.md", "link.md"] {
            let sb = sandbox(&[("proj/AGENTS.md", &format!("TOP @{target} @c2.md")), ("proj/c1.md", "ONE-BODY"), ("proj/c2.md", "TWO-BODY")]);
            symlink("c1.md", sb.path("proj/link.md")).unwrap();
            if denied {
                sb.write("home/.ommd/settings.json", r#"{"permissions": {"deny": ["Read(./c1.md)"]}}"#);
            }
            let (sent, _) = print(&sb, &[]);
            assert_eq!((sent.contains("ONE-BODY"), sent.contains("TWO-BODY")), (!denied, true), "{target} denied={denied}");
        }
    }
}

/// AC-312-10、11：外部匯入預設不載入；使用者層與 managed 可以核准，專案不能自行核准。
#[test]
fn sa349_external_imports_need_approval() {
    let cases = [
        (None, "", false),
        (Some("home/.ommd/settings.json"), "out/x.md", true),
        (Some("home/.ommd/settings.json"), "out/", true),
        (Some("home/.ommd/settings.json"), "other/", false),
        (Some("managed.json"), "out/", true),
        (Some("proj/.claude/settings.json"), "out/", false),
        (Some("proj/.claude/settings.local.json"), "out/", false),
    ];
    for (file, entry, loaded) in cases {
        let sb = sandbox(&[("proj/AGENTS.md", "TOP @../out/x.md"), ("out/x.md", "OUTSIDE-BODY")]);
        if let Some(file) = file {
            let entry = format!("{}/{entry}", sb.path("").display().to_string().trim_end_matches('/'));
            sb.write(file, &json!({"trustedExternalRules": [entry]}).to_string());
        }
        let (sent, run) = print(&sb, &[]);
        assert!(sent.contains("TOP @../out/x.md"), "{sent}");
        assert_eq!(sent.contains("OUTSIDE-BODY"), loaded, "{file:?} {entry}");
        let shown = warnings(&run);
        assert_eq!(shown.len(), usize::from(!loaded), "{file:?} {entry}：{}", run.stderr);
        assert!(!run.stderr.contains("OUTSIDE-BODY"), "{}", run.stderr);
    }
}

/// AC-312-12：不存在時只寫 debug log；沒有讀取權限時警告一行，其他檔案照常。
#[test]
fn sa349_failures_are_reported() {
    let sb = sandbox(&[("proj/AGENTS.md", "TOP @missing.md @locked.md @c1.md"), ("proj/locked.md", "LOCKED-BODY"), ("proj/c1.md", "ONE-BODY")]);
    std::fs::set_permissions(sb.path("proj/locked.md"), std::fs::Permissions::from_mode(0o000)).unwrap();
    // root 不受檔案權限限制。
    let readable = std::fs::read(sb.path("proj/locked.md")).is_ok();
    let log = sb.path("debug.log");
    let (sent, run) = print(&sb, &["--debug-file", log.to_str().unwrap()]);
    assert_eq!((sent.contains("ONE-BODY"), sent.contains("LOCKED-BODY")), (true, readable));
    let shown = warnings(&run);
    assert_eq!(shown.len(), usize::from(!readable), "{}", run.stderr);
    assert!(shown.iter().all(|line| line.contains("locked.md")), "{shown:?}");
    assert!(!run.stderr.contains("missing.md"), "{}", run.stderr);
    let log = std::fs::read_to_string(log).unwrap();
    assert!(log.lines().any(|line| line.contains("[imports]") && line.contains("missing.md")), "{log}");
}

/// AC-312-13：`--bare` 與 `--safe-mode` 不載入指示檔，也就沒有匯入。
#[test]
fn sa349_disabled_with_the_instruction_files() {
    for (args, loaded) in [(&[][..], true), (&["--bare"], false), (&["--safe-mode"], false)] {
        let sb = sandbox(&[("proj/AGENTS.md", "TOP @c1.md @../out/x.md"), ("proj/c1.md", "ONE-BODY"), ("out/x.md", "OUTSIDE-BODY")]);
        let (sent, run) = print(&sb, args);
        assert_eq!((sent.contains("TOP @c1.md"), sent.contains("ONE-BODY")), (loaded, loaded), "{args:?}");
        assert_eq!(warnings(&run).len(), usize::from(loaded), "{args:?}：{}", run.stderr);
    }
}

/// `--bare --add-dir`：附加目錄的指示檔可以匯入同一目錄內的檔案。
#[test]
fn sa349_added_directories_expand_imports() {
    let sb = sandbox(&[("extra/AGENTS.md", "EXTRA-TOP @e.md @../out/x.md"), ("extra/e.md", "EXTRA-IMPORT"), ("out/x.md", "OUTSIDE-BODY")]);
    let dir = sb.path("extra");
    let (sent, run) = print(&sb, &["--bare", "--add-dir", dir.to_str().unwrap()]);
    let seen = ["EXTRA-TOP", "EXTRA-IMPORT", "OUTSIDE-BODY"].map(|text| sent.contains(text));
    assert_eq!(seen, [true, true, false], "{sent}");
    assert_eq!(warnings(&run).len(), 1, "{}", run.stderr);
}

/// FR-312-11：`context all` 逐一列出指示檔與匯入的檔案，並計入記憶檔用量。
#[test]
fn sa349_context_lists_imported_files() {
    let sb = sandbox(&[("proj/AGENTS.md", "TOP @c1.md"), ("proj/c1.md", &"x".repeat(4000))]);
    let run = sb.run(&["context", "all"]);
    assert_eq!(run.code, Some(0), "{}", run.stderr);
    let row = |text: &str| run.stdout.lines().find(|line| line.contains(text)).unwrap_or_else(|| panic!("沒有 {text}：{}", run.stdout));
    // 一筆明細：名稱過長時換行，token 數在最後一行（D-042）。
    let entry = |text: &str| {
        let lines = run.stdout.lines().skip_while(|line| !line.contains(text)).map(|l| l.trim_matches(|c| c == '║' || c == ' '));
        let mut joined = Vec::new();
        for line in lines {
            joined.push(line);
            if line.rsplit(' ').next().is_some_and(|n| n.parse::<u64>().is_ok()) {
                break;
            }
        }
        joined.join(" ")
    };
    let import = entry("project import:");
    assert!(import.starts_with(&format!("project import: {} ", sb.path("proj/c1.md").display())) && import.ends_with(" 1000"), "{}", run.stdout);
    let main = entry("project AGENTS.md:");
    assert!(main.starts_with(&format!("project AGENTS.md: {} ", sb.path("proj/AGENTS.md").display())) && main.ends_with(" 3"), "{}", run.stdout);
    assert!(row("記憶／AGENTS.md").contains("1003"), "{}", run.stdout);
}
