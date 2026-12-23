# SA-318（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-318（P2）的一部分：`-p` 不支援的斜線指令回覆不可用（REQ-296 FR-296-03）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd`（分支 `SA-318-swe-ommd`，已建好）。

## 需求
- `-p` 收到清單內 16 個指令時，印 `/<名稱> isn't available in this environment.`，不送模型、不執行，結束碼 0；json 與 stream-json 為 `success`。
- 不做：`/permissions`、`/usage-credits`、尚未支援的 CC 名稱、本機執行的指令、技能展開。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/default/print_unavailable.rs`
```
//! SA-318（REQ-296 FR-296-03）：`-p` 不支援的斜線指令，在本機回覆後結束，不送模型、不執行。

use super::print_code_review::Output;
use oh_my_moda_agent::slash_commands::registry::{self, PrintKind};
use std::io::Write;

/// prompt 是 `-p` 不支援的指令時，印出說明並以結束碼 0 結束行程；否則直接返回。
/// `--disable-slash-commands` 時相同（REQ-027 FR-027-04）。
pub(super) fn handle(prompt: &str, out: &Output<'_>) {
    let Some(command) = registry::from_prompt(prompt).filter(|c| c.print == PrintKind::Unavailable) else { return };
    let text = format!("{} isn't available in this environment.", command.name);
    match out.format {
        "json" | "stream-json" => println!("{}", (out.make_result)(false, "success", &text)),
        _ => println!("{text}"),
    }
    let _ = std::io::stdout().flush();
    std::process::exit(0);
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa318_print_unavailable.rs`
```
//! SA-318（REQ-296 AC-296-02、03、07）：`-p` 不支援的斜線指令在本機回覆，不送模型。
//!
//! 端點指向沒有服務的埠：只要送出請求就會失敗，結束碼不是 0。
#![cfg(unix)]

use serde_json::Value;
use std::io::Write;
use std::process::{Command, Output, Stdio};

/// 在隔離的 HOME 執行 `ommd`；`input` 為 stdin。回傳輸出與 `m1` 是否存在。
fn run(args: &[&str], input: &str) -> (Output, bool) {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for name in ["home", "work"] {
        std::fs::create_dir(root.join(name)).unwrap();
    }
    std::fs::write(root.join("managed.json"), "{}").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_ommd"))
        .args(args)
        .current_dir(root.join("work"))
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap())
        .env("HOME", root.join("home"))
        .env("OMMD_SESSIONS_DIR", root.join("sessions"))
        .env("OMMD_MEMORY_DIR", root.join("memory"))
        .env("OMMD_MANAGED_SETTINGS_FILE", root.join("managed.json"))
        .env("OMMD_BASE_URL", "http://127.0.0.1:1")
        .env("OMMD_AUTH_TOKEN", "test-fake-token")
        .env("OMMD_TRUST_WORKSPACE", "1")
        .env("OMMD_MODEL", "stub")
        .env("NO_PROXY", "127.0.0.1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let out = child.wait_with_output().unwrap();
    (out, root.join("work/m1").exists())
}

fn message(name: &str) -> String {
    format!("{name} isn't available in this environment.")
}

fn assert_text(out: &Output, name: &str) {
    assert!(out.status.success(), "{name}：{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim_end(), message(name));
}

#[test]
fn replies_locally_without_side_effects() {
    assert_text(&run(&["-p", "/help"], "").0, "/help");
    assert_text(&run(&["-p"], "/help").0, "/help");
    assert_text(&run(&["-p", "/plan", "--disable-slash-commands"], "").0, "/plan");
    let (out, created) = run(&["-p", "/run touch m1"], "");
    assert_text(&out, "/run");
    assert!(!created, "不得執行命令");
}

#[test]
fn json_result_is_a_success() {
    let (out, _) = run(&["-p", "/login", "--output-format", "json"], "");
    assert!(out.status.success(), "{out:?}");
    let result: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!((result["subtype"].as_str(), result["is_error"].as_bool()), (Some("success"), Some(false)));
    assert_eq!(result["result"], message("/login"));
    assert!(result.get("local_command").is_none());
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/registry.rs`（2 處，用 Edit）

1. 舊：
```
    ForegroundReview,
    /// 維持現況
```
新：
```
    ForegroundReview,
    /// 不支援：在本機回覆不可用，不送模型、不執行（REQ-296 FR-296-03）。
    Unavailable,
    /// 維持現況
```

2. 舊：
```
use PrintKind::{ForegroundReview, Unchanged};
```
新：
```
use PrintKind::{ForegroundReview, Unavailable, Unchanged};
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/registry/tests.rs`（1 處，用 Edit）

1. 舊：
```
#[test]
fn prompt_name_ends_at_first_whitespace() {
```
新：
```
/// 會執行命令或需要互動的指令，在 `-p` 一律不可用（FR-296-03）。
#[test]
fn interactive_commands_are_unavailable_in_print_mode() {
    for name in ["/exit", "/help", "/login", "/permission-mode", "/run", "/skill"] {
        assert_eq!(find(name).map(|c| c.print), Some(PrintKind::Unavailable), "{name}");
    }
}

#[test]
fn prompt_name_ends_at_first_whitespace() {
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`（2 處，用 Edit）

1. 舊：
```
mod print_prompts;
```
新：
```
mod print_prompts;
mod print_unavailable;
```

2. 舊：
```
        print_code_review::handle(&prompt_text,
```
新：
```
        print_unavailable::handle(&prompt_text, &review_output); print_code_review::handle(&prompt_text,
```

## 步驟 6：把 16 個指令的種類由 `Unchanged` 改為 `Unavailable`
用 Bash 執行（逐字照抄）：
```
perl -pi -e 's{Unchanged}{Unavailable} if m{cmd[(].(/agent|/copy|/exit|/help|/keybindings|/login|/logout|/permission-mode|/plan|/quit|/resume|/run|/skill|/skill-doctor|/statusline|/teleport).,}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd/oh-my-moda/crates/oh-my-moda-agent/src/slash_commands/registry.rs
```

## 步驟 7：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^### -p 也套用 --permission-mode（D-057）}{### -p 不支援的斜線指令（SA-318）$n${n}v0.11.0 起（尚未出版），`-p` 收到下列指令時，在本機回覆不可用，不執行也不送模型，結束碼 0：`/agent`、`/copy`、`/exit`、`/help`、`/keybindings`、`/login`、`/logout`、`/permission-mode`、`/plan`、`/quit`、`/resume`、`/run`、`/skill`、`/skill-doctor`、`/statusline`、`/teleport`。之前的版本會把這些文字當成一般訊息送給模型。$n$n### -p 也套用 --permission-mode（D-057）}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd diff --stat docs/usage.md`，應為 4 行新增。

## 步驟 8：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd status --short`（應為 4 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd commit -m 'SA-318: -p 不支援的斜線指令回覆不可用（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-318-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-318-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

SA-318 試跑已完成（未 push、未開 PR、未寫合併單、未改 backlog/changelog，未通知 lead/platform；未跑測試）。

commit: 3c4dbb45ff3c345a532af522220b03349e8323f1

步驟 8 第 4 項原始輸出：
```
[SA-318-swe-ommd 3c4dbb45f] SA-318: -p 不支援的斜線指令回覆不可用（試跑）
 6 files changed, 120 insertions(+), 18 deletions(-)
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/src/commands/default/print_unavailable.rs
 create mode 100644 oh-my-moda/crates/oh-my-moda-cli/tests/sa318_print_unavailable.rs
commit 3c4dbb45ff3c345a532af522220b03349e8323f1
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 02:18:59 2026 +0800

    SA-318: -p 不支援的斜線指令回覆不可用（試跑）

 docs/usage.md                                      |  4 ++
 .../src/slash_commands/registry.rs                 | 36 +++++------
 .../src/slash_commands/registry/tests.rs           |  8 +++
 .../crates/oh-my-moda-cli/src/commands/default.rs  |  3 +-
 .../src/commands/default/print_unavailable.rs      | 18 ++++++
 .../tests/sa318_print_unavailable.rs               | 69 ++++++++++++++++++++++
 6 files changed, 120 insertions(+), 18 deletions(-)
```
(status --short 為空；show --stat HEAD 為 6 個檔。)

步驟 8 第 6 項輸出如下：
 .../crates/oh-my-moda-cli/src/commands/default.rs  |  3 +-
 .../src/commands/default/print_unavailable.rs      | 18 ++++++
 .../tests/sa318_print_unavailable.rs               | 69 ++++++++++++++++++++++
 6 files changed, 120 insertions(+), 18 deletions(-)
```
(status --short 為空；show --stat HEAD 為 6 個檔。)

已確認：不再出現 `REPLY-PENDING`（第 5 項已執行）。
