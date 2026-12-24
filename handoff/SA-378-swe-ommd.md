# SA-378（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-378（Low）第一步：ommd 自行啟動的背景行程經由 `CLAUDE_CODE_PROCESS_WRAPPER` 或 `processWrapper` 指定的程式執行（REQ-329）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd`（分支 `SA-378-swe-ommd`，已建好）。

## 需求
- `--bg` 的工作行程、`respawn`、`attach` 都用同一個函式建立命令；有設定啟動器時放在最前面。
- 優先順序：managed 的變數、managed 的 `processWrapper`、使用者設定的變數、shell 的變數、使用者設定的 `processWrapper`。專案層、local 層與 `--settings` 忽略。
- 值是引數清單，不是 shell 命令；第一項必須是絕對路徑，指向可執行的一般檔案。
- 設定無效時不啟動：`--bg` 在建立 worktree 與背景紀錄之前結束，`respawn` 在停止原行程之前結束，結束碼 1。訊息含設定名稱與原因，不含引數。
- 不做：啟動器沒有 `exec` 時標示失敗（FR-329-07）、`/status` 與 `doctor` 顯示（FR-329-09）、忽略專案層設定時寫 debug log。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 11 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/process_wrapper.rs`
```
//! SA-378（REQ-329）：ommd 啟動自己的背景行程時要經過的企業啟動器。
//!
//! 只採用 managed、使用者層與 shell 環境變數；專案層、local 層與 `--settings` 忽略。
//! 錯誤訊息只含設定名稱、來源與程式路徑，不含啟動器的引數（可能有權杖）。

use super::broken_files::{LayerFile, read_layer_file};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// 指定啟動器的環境變數；也可寫在設定檔的 `env` 區塊。
pub const PROCESS_WRAPPER_ENV: &str = "CLAUDE_CODE_PROCESS_WRAPPER";
const KEY: &str = "processWrapper";
/// 引號外出現就是設定錯誤的字元。
const SHELL_CHARS: &str = ";|&$()`<>";

/// 生效的啟動器。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launcher {
    pub program: PathBuf,
    pub args: Vec<String>,
    /// 設定的原文；以 [`PROCESS_WRAPPER_ENV`] 傳給子行程。
    pub raw: String,
}

/// 一個來源的設定值。
struct Candidate {
    name: &'static str,
    source: &'static str,
    value: Value,
}

impl Candidate {
    fn new(name: &'static str, source: &'static str, value: Option<&Value>) -> Option<Self> {
        let value = value.filter(|v| !v.is_null() && !v.as_str().is_some_and(|s| s.trim().is_empty()))?;
        Some(Self { name, source, value: value.clone() })
    }

    fn parse(self) -> Result<Launcher, String> {
        let raw = self.value.as_str().ok_or("must be a string");
        raw.map_err(str::to_string)
            .and_then(parse)
            .map_err(|e| format!("Error: invalid {} ({}): {e}", self.name, self.source))
    }
}

/// 依現行設定取得啟動器；沒有設定回 `None`，設定無效回錯誤。
pub fn resolve() -> Result<Option<Launcher>, String> {
    let shell = match std::env::var(PROCESS_WRAPPER_ENV) {
        Ok(value) => Some(value),
        Err(std::env::VarError::NotPresent) => None,
        Err(_) => return Err(format!("Error: invalid {PROCESS_WRAPPER_ENV} (environment): not valid UTF-8")),
    };
    let managed = super::resolve_managed_settings();
    let layers: Vec<_> = managed.into_iter().chain(super::candidate_settings_paths()).collect();
    from_layers(&layers, shell)
}

/// 優先順序：managed 的變數、managed 的鍵、使用者設定的變數、shell 的變數、使用者設定的鍵。
fn from_layers(layers: &[(String, PathBuf)], shell: Option<String>) -> Result<Option<Launcher>, String> {
    let (mut managed, mut user_env, mut user_key) = (Vec::new(), Vec::new(), Vec::new());
    for (layer, path) in layers.iter().filter(|(layer, _)| matches!(layer.as_str(), "managed" | "user")) {
        let obj = match read_layer_file(layer, path) {
            LayerFile::Absent => continue,
            LayerFile::Broken(_) => return Err(format!("Error: cannot read {KEY} from settings file {path:?}")),
            LayerFile::Object(obj) => obj,
        };
        let env = obj.get("env").and_then(|env| env.get(PROCESS_WRAPPER_ENV));
        if layer == "managed" {
            managed.extend(Candidate::new(PROCESS_WRAPPER_ENV, "managed settings", env));
            managed.extend(Candidate::new(KEY, "managed settings", obj.get(KEY)));
        } else {
            user_env.extend(Candidate::new(PROCESS_WRAPPER_ENV, "user settings", env));
            user_key.extend(Candidate::new(KEY, "user settings", obj.get(KEY)));
        }
    }
    let shell = shell.map(Value::String);
    let shell = Candidate::new(PROCESS_WRAPPER_ENV, "environment", shell.as_ref());
    let first = managed.into_iter().chain(user_env).chain(shell).chain(user_key).next();
    first.map(Candidate::parse).transpose()
}

fn parse(raw: &str) -> Result<Launcher, String> {
    let text = raw.trim();
    let mut words = if text.starts_with('[') {
        serde_json::from_str::<Vec<String>>(text).map_err(|_| "not a valid JSON array of strings")?
    } else {
        split(text)?
    };
    if words.is_empty() {
        return Err("the command is empty".to_string());
    }
    let program = PathBuf::from(words.remove(0));
    check_program(&program)?;
    Ok(Launcher { program, args: words, raw: raw.to_string() })
}

/// 以空白分隔；雙引號內的空白保留，單引號是一般字元，不展開任何內容。
fn split(text: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quoted = false;
    for c in text.chars() {
        if c == '"' {
            quoted = !quoted;
            word.get_or_insert_default();
        } else if quoted {
            word.get_or_insert_default().push(c);
        } else if c.is_whitespace() {
            words.extend(word.take());
        } else if SHELL_CHARS.contains(c) {
            return Err(format!("`{c}` is not allowed outside double quotes; it is not a shell command"));
        } else {
            word.get_or_insert_default().push(c);
        }
    }
    if quoted {
        return Err("unclosed double quote".to_string());
    }
    words.extend(word);
    Ok(words)
}

/// 必須是絕對路徑，指向可執行的一般檔案（可為連結）。
fn check_program(program: &Path) -> Result<(), String> {
    if !program.is_absolute() {
        return Err(format!("{program:?} is not an absolute path"));
    }
    let meta = std::fs::metadata(program).map_err(|e| format!("cannot use {program:?}: {}", e.kind()))?;
    if !meta.is_file() {
        return Err(format!("{program:?} is not a regular file"));
    }
    #[cfg(unix)]
    if std::os::unix::fs::PermissionsExt::mode(&meta.permissions()) & 0o111 == 0 {
        return Err(format!("{program:?} is not executable"));
    }
    Ok(())
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/process_wrapper/tests.rs`
```
use super::*;
use serde_json::json;
use tempfile::TempDir;

/// 一定存在且可執行的程式。
const SH: &str = "/bin/sh";

fn layer(dir: &TempDir, layer: &str, body: Value) -> (String, PathBuf) {
    let path = dir.path().join(format!("{layer}.json"));
    std::fs::write(&path, body.to_string()).unwrap();
    (layer.to_string(), path)
}

/// 變數與鍵都設定，以第一個引數分辨來源。
fn both(name: &str) -> Value {
    json!({"env": {PROCESS_WRAPPER_ENV: format!("{SH} {name}-env")}, KEY: format!("{SH} {name}-key")})
}

fn picked(layers: &[(String, PathBuf)], shell: Option<&str>) -> Option<String> {
    let found = from_layers(layers, shell.map(str::to_string)).unwrap();
    found.map(|l| l.args.join(","))
}

#[test]
fn sources_follow_the_documented_order() {
    let dir = tempfile::tempdir().unwrap();
    let key = |name: &str| json!({KEY: format!("{SH} {name}-key")});
    let shell = format!("{SH} shell");
    let shell = Some(shell.as_str());
    let user = layer(&dir, "user", both("user"));
    let managed = layer(&dir, "managed", both("managed"));
    assert_eq!(picked(&[managed, user.clone()], shell).as_deref(), Some("managed-env"));
    let managed = layer(&dir, "managed", key("managed"));
    assert_eq!(picked(&[managed, user.clone()], shell).as_deref(), Some("managed-key"));
    assert_eq!(picked(&[user], shell).as_deref(), Some("user-env"));
    let user = layer(&dir, "user", key("user"));
    assert_eq!(picked(&[user.clone()], shell).as_deref(), Some("shell"));
    assert_eq!(picked(&[user], None).as_deref(), Some("user-key"));
}

#[test]
fn project_local_custom_and_blank_values_are_ignored() {
    let dir = tempfile::tempdir().unwrap();
    let layers = [
        layer(&dir, "custom", both("x")),
        layer(&dir, "local", both("x")),
        layer(&dir, "project", both("x")),
        layer(&dir, "user", json!({"env": {PROCESS_WRAPPER_ENV: ""}, KEY: " "})),
        ("user".to_string(), dir.path().join("missing.json")),
    ];
    assert_eq!(picked(&layers, Some("")), None);
}

#[test]
fn broken_files_are_errors() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["managed", "user"] {
        let path = dir.path().join("broken.json");
        std::fs::write(&path, "{").unwrap();
        assert!(from_layers(&[(name.to_string(), path)], None).is_err(), "{name}");
    }
}

#[test]
fn arguments_are_split_without_a_shell() {
    let args = |raw: &str| parse(raw).unwrap().args;
    assert_eq!(args(r#"/bin/sh --profile "c c""#), ["--profile", "c c"]);
    assert_eq!(args(r#"["/bin/sh", "--profile", "c c"]"#), ["--profile", "c c"]);
    assert_eq!(args(r#""/bin/sh" --profile="c c""#), ["--profile=c c"]);
    assert_eq!(args("/bin/sh 'c c'"), ["'c", "c'"]);
    assert_eq!(args(r#"/bin/sh "" "a;b" *"#), ["", "a;b", "*"]);
}

#[test]
fn invalid_commands_are_rejected() {
    let bad = ["sh", "bin/sh", "/no/such", "/bin", "/bin/sh; ls", "/bin/sh $X", "[1]", "[", "[]", r#"/bin/sh "a"#];
    for raw in bad {
        assert!(parse(raw).is_err(), "{raw}");
    }
    let dir = tempfile::tempdir().unwrap();
    let plain = dir.path().join("plain");
    std::fs::write(&plain, "x").unwrap();
    assert!(parse(plain.to_str().unwrap()).unwrap_err().contains("not executable"));
}

#[test]
fn errors_name_the_setting_but_not_the_arguments() {
    let dir = tempfile::tempdir().unwrap();
    for raw in ["/no/such --token FAKE-SECRET", "/bin/sh --token FAKE-SECRET;", "[FAKE-SECRET"] {
        let error = from_layers(&[layer(&dir, "user", json!({KEY: raw}))], None).unwrap_err();
        assert!(error.contains("processWrapper (user settings)"), "{error}");
        assert!(!error.contains("FAKE-SECRET"), "{error}");
    }
    let error = from_layers(&[layer(&dir, "user", json!({KEY: 5}))], None).unwrap_err();
    assert!(error.contains("must be a string"), "{error}");
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/background/launcher.rs`
```
//! SA-378（REQ-329）：以 ommd 自己的執行檔啟動新行程的唯一入口。

use oh_my_moda_config::settings::process_wrapper::{PROCESS_WRAPPER_ENV, resolve};
use std::process::Command;

/// 執行 ommd 的命令；有設定啟動器時由它執行。設定無效時回錯誤，不改為直接執行。
pub(super) fn command() -> Result<Command, String> {
    let exe = std::env::current_exe().map_err(|e| format!("Error: cannot locate ommd: {e}"))?;
    let Some(launcher) = resolve()? else {
        return Ok(Command::new(exe));
    };
    let mut cmd = Command::new(launcher.program);
    cmd.args(launcher.args).arg(exe).env(PROCESS_WRAPPER_ENV, launcher.raw);
    Ok(cmd)
}

/// `--bg` 在建立 worktree 與背景紀錄之前檢查；設定無效時以結束碼 1 結束。
pub(crate) fn check_at_startup(args: &crate::Args) {
    if !args.background {
        return;
    }
    if let Err(e) = resolve() {
        eprintln!("{e}");
        std::process::exit(1);
    }
}
```

## 步驟 4：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa378_process_wrapper.rs`
```
//! SA-378：背景行程經由企業啟動器執行（REQ-329 AC-329-01、02、04、05 的一部分）。
#![cfg(target_os = "linux")]

mod d114_support;

use d114_support::*;
use serde_json::json;

const USER: &str = "home/.ommd/settings.json";
const ENV: &str = "CLAUDE_CODE_PROCESS_WRAPPER";

/// 把收到的引數逐行記在 `<腳本>.log`，去掉自己的兩個引數後執行其餘命令。
fn launcher(sb: &Sandbox, name: &str) -> String {
    let body = r#"for a in "$@"; do echo "$a" >> "$0.log"; done; shift 2; exec "$@""#;
    format!("{} --profile {}", sb.script(name, body).display(), r#""c c""#)
}

fn log(sb: &Sandbox, name: &str) -> Vec<String> {
    let text = std::fs::read_to_string(sb.path(&format!("bin/{name}.log"))).unwrap_or_default();
    text.lines().map(str::to_string).collect()
}

fn launches(sb: &Sandbox, name: &str) -> usize {
    log(sb, name).iter().filter(|l| *l == "--profile").count()
}

#[test]
fn background_and_respawn_run_through_the_launcher() {
    let sb = Sandbox::new();
    let command = launcher(&sb, "launch");
    sb.write(USER, &json!({"env": {ENV: command}}).to_string());
    let id = sb.background(&["--trust-workspace", SLOW]);
    let args = log(&sb, "launch");
    assert_eq!(args[..2], ["--profile", "c c"]);
    assert!(args[2].starts_with('/') && args[2].ends_with("/ommd"), "{args:?}");
    assert!(args.iter().any(|a| a == SLOW), "{args:?}");
    assert_eq!(launches(&sb, "launch"), 1);

    let r = sb.run(&["respawn", &id]);
    assert_eq!(r.code, Some(0), "{}", r.stderr);
    wait_for("重啟後的工作行程", || launches(&sb, "launch") == 3);
}

#[test]
fn managed_settings_win_and_project_settings_are_ignored() {
    let sb = Sandbox::new();
    sb.trust(&["proj"]);
    let [managed, user, project] = ["managed", "user", "project"].map(|name| launcher(&sb, name));
    sb.write("managed.json", &json!({"processWrapper": managed}).to_string());
    sb.write(USER, &json!({"env": {ENV: user}}).to_string());
    let body = json!({"env": {ENV: project}, "processWrapper": project}).to_string();
    sb.write("proj/.claude/settings.json", &body);
    sb.background(&[SLOW]);
    assert_eq!(sb.marks(), ["managed"]);

    sb.clear_marks();
    sb.write("managed.json", "{}");
    sb.write(USER, "{}");
    sb.background(&[SLOW]);
    assert!(sb.marks().is_empty(), "{:?}", sb.marks());
}

#[test]
fn an_invalid_launcher_starts_nothing() {
    let sb = Sandbox::new();
    for value in ["/no/such --token FAKE-SECRET", "ommd-launcher", "/bin/sh; ls", "[x"] {
        sb.write(USER, &json!({"processWrapper": value}).to_string());
        let r = sb.run(&["--background", "-p", SLOW]);
        assert_eq!(r.code, Some(1), "{value}: {}", r.stderr);
        assert!(r.stderr.contains("processWrapper (user settings)"), "{}", r.stderr);
        assert!(!r.stderr.contains("FAKE-SECRET"), "{}", r.stderr);
        assert!(sb.records().is_empty(), "{value}");
        assert_eq!(sb.hits(), 0, "{value}");
    }
}

#[test]
fn an_invalid_launcher_does_not_stop_the_running_session() {
    let sb = Sandbox::new();
    let id = sb.background(&["--trust-workspace", SLOW]);
    let pid = sb.pid(&id);
    sb.write(USER, &json!({"processWrapper": "/no/such"}).to_string());
    let r = sb.run(&["respawn", &id]);
    assert_eq!(r.code, Some(1), "{}", r.stderr);
    assert!(r.stderr.contains("processWrapper"), "{}", r.stderr);
    assert!(alive(pid) && sb.pid(&id) == pid);
}
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings.rs`（1 處，用 Edit）

1. 舊：
```
pub mod plugin_redirects;
```
新：
```
pub mod plugin_redirects;
pub mod process_wrapper;
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/background/mod.rs`（1 處，用 Edit）

1. 舊：
```
mod kill;
```
新：
```
mod kill;
pub(crate) mod launcher;
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/main.rs`（1 處，用 Edit）

1. 舊：
```
    workspace_trust::at_startup(&args);
```
新：
```
    workspace_trust::at_startup(&args); commands::background::launcher::check_at_startup(&args);
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/background/daemon.rs`（2 處，用 Edit）

1. 舊：
```
        let exe = std::env::current_exe().unwrap_or_else(|_| "ommd".into());
        let spawned = Command::new(exe)
            .args(std::env::args().skip(1))
            .env(super::super::trust::WORKER_ENV, &record.id)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
```
新：
```
        let spawned = super::super::launcher::command().and_then(|mut cmd| {
            cmd.args(std::env::args().skip(1))
                .env(super::super::trust::WORKER_ENV, &record.id)
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            cmd.spawn().map_err(|e| e.to_string())
        });
```

2. 舊：
```
    use std::process::{Command, Stdio};
```
新：
```
    use std::process::Stdio;
```

## 步驟 9：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/background/respawn.rs`（2 處，用 Edit）

1. 舊：
```
    super::process::terminate(session);
```
新：
```
    let mut cmd = super::launcher::command()?; // 早於終止舊行程（FR-329-06）
    super::process::terminate(session);
```

2. 舊：
```
    let exe = std::env::current_exe().map_err(|e| format!("Error: cannot locate ommd: {e}"))?;
    let mut cmd = std::process::Command::new(exe);
```
新：整行刪除，不留空行。

## 步驟 10：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/background/attach.rs`（1 處，用 Edit）

1. 舊：
```
    let exe = std::env::current_exe().unwrap_or_else(|_| "ommd".into());
    let mut cmd = std::process::Command::new(exe);
```
新：
```
    let mut cmd = super::launcher::command().unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1);
    });
```

## 步驟 11：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e '$_ .= q{- 企業啟動器（尚未出版）：設定環境變數 `CLAUDE_CODE_PROCESS_WRAPPER` 或設定鍵 `processWrapper` 後，`--bg`、`respawn`、`attach` 啟動的 ommd 都經由該程式執行。值是絕對路徑加引數（例：`/opt/corp/launch --profile dev`），含空白的部分用雙引號包住，也可寫成 JSON 字串陣列；不經過 shell。優先順序為 managed 的變數、managed 的鍵、使用者設定 `env` 的變數、shell 的變數、使用者設定的鍵；專案設定與 `--settings` 忽略。啟動器必須以 `exec "$@"` 結束，並保留環境變數與工作目錄。設定無效時不啟動，結束碼 1；`-p` 與互動模式不受影響。自己輸入的 `ommd` 不經過啟動器。}.chr(10) if index($_, q{- 限制：只支援 Unix。不帶 prompt 的 })==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd diff --stat docs/usage.md`，應為 1 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 12：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd status --short`（應為 7 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd commit -m 'SA-378: 背景行程經由企業啟動器執行（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd show --stat HEAD`（應為 11 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-378-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

Commit: 01910b7c231bea2815cd18346b4470e2a58562ad

status --short（無輸出）：

```
```

show --stat HEAD：

```
commit 01910b7c231bea2815cd18346b4470e2a58562ad
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 12:53:31 2026 +0800

    SA-378: 背景行程經由企業啟動器執行（試跑）

 docs/usage.md                                      |   1 +
 .../src/commands/background/attach.rs              |   6 +-
 .../src/commands/background/daemon.rs              |  18 +--
 .../src/commands/background/launcher.rs            |  26 ++++
 .../oh-my-moda-cli/src/commands/background/mod.rs  |   1 +
 .../src/commands/background/respawn.rs             |   3 +-
 oh-my-moda/crates/oh-my-moda-cli/src/main.rs       |   1 +
 .../oh-my-moda-cli/tests/sa378_process_wrapper.rs  |  87 +++++++++++++
 .../crates/oh-my-moda-config/src/settings.rs       |   1 +
 .../src/settings/process_wrapper.rs                | 140 +++++++++++++++++++++
 .../src/settings/process_wrapper/tests.rs          |  96 ++++++++++++++++
 11 files changed, 367 insertions(+), 13 deletions(-)
```

測試：未跑測試


## 退回修正 1
檢查 commit 01910b7c2 發現 4 個檔與本單不同，其他 7 個檔正確。依序用 Bash 逐字執行，每項貼原始輸出。

1. 註解前 4 行句尾的半形句點改回全形句號。執行：
```
perl -pi -e 's/[.]$/。/ if $.<=4' /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/process_wrapper.rs
```
2. 還原兩個測試字串。執行：
```
perl -pi -e '$_=q{    assert_eq!(args(r#""/bin/sh" --profile="c c""#), ["--profile=c c"]);}.chr(10) if index($_, q{--profile=c c})>0; $_=q{    let bad = ["sh", "bin/sh", "/no/such", "/bin", "/bin/sh; ls", "/bin/sh $X", "[1]", "[", "[]", r#"/bin/sh "a"#];}.chr(10) if index($_, q{let bad = })>0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/process_wrapper/tests.rs
```
3. 兩個呼叫合併成一行（`main.rs` 上限 200 行，目前 201 行）。執行：
```
perl -pi -e '$_=q{    workspace_trust::at_startup(&args); commands::background::launcher::check_at_startup(&args);}.chr(10) if index($_, q{    workspace_trust::at_startup})==0; $_=q{} if index($_, q{    commands::background::launcher::check})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/main.rs
```
4. 刪除「企業啟動器」那一行多出的反斜線。執行：
```
perl -pi -e '$b=chr(92); $_=join(q{}, split(quotemeta($b), $_)) if index($_, q{- 企業啟動器})==0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/docs/usage.md
```
5. 執行：
```
sha256sum /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/process_wrapper.rs /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/process_wrapper/tests.rs /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/main.rs /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/docs/usage.md
```
輸出必須與下面完全相同。有任何一行不同就停下來回報是哪個檔，不要自行改檔，不要提交。
```
0e7f24d319dc85028b426458d3a2c87a02eb340a68ebf085436ca7a6aabcb12a  /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/process_wrapper.rs
04967982a4400bb6e8e99feba793a9ca91bbee657462c52025dbad552eb052e1  /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/process_wrapper/tests.rs
56c4d43d83542b4bf99415b53a781612320dc9d0147c26fdacd78d9746ed9c3e  /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/main.rs
c8c2cf71e74a7594ed43441826089528fb74bd3d4ec8b66bab16e2970798c209  /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/docs/usage.md
```
6. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd commit -am 'SA-378: 還原與交接單不同的內容（試跑）'`
7. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd log --oneline -2`，在畫面回報結果後結束。不要跑測試，不要改其他檔案。


## 退回修正 2
停下來回報是正確的。只剩 `tests.rs` 一行多了反斜線，其他檔都已正確。依序用 Bash 逐字執行，每項貼原始輸出。

1. 執行：
```
perl -pi -e '$b=chr(92); $_=join(q{}, split(quotemeta($b), $_)) if index($_, q{--profile=c c})>0' /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/process_wrapper/tests.rs
```
2. 執行 `sha256sum /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd/oh-my-moda/crates/oh-my-moda-config/src/settings/process_wrapper/tests.rs`
輸出必須以 `04967982a4400bb6e8e99feba793a9ca91bbee657462c52025dbad552eb052e1` 開頭；不同就停下來回報，不要提交。
3. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd commit -am 'SA-378: 還原與交接單不同的內容（試跑）'`
4. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-378-swe-ommd log --oneline -2`，在畫面回報結果後結束。不要跑測試，不要改其他檔案。
