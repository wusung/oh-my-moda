# SA-030（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-030（Medium）的一部分：`--append-system-prompt-file` 與重複的附加旗標（REQ-030 FR-030-03～05）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd`（分支 `SA-030-swe-ommd`，已建好）。

## 需求
- `--append-system-prompt-file <路徑>` 的內容附加在 system prompt 末尾；與 `--append-system-prompt` 並用時檔案在前，中間空一行。
- 檔案無法讀取時印 `Error: Append system prompt file not found: <路徑>`，結束碼 1，不送出請求。
- 重複指定 `--append-system-prompt` 時以最後一個為準。
- 不做：`--system-prompt` 與 `--system-prompt-file`（取代時的行為待 Lead 裁決）。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 5 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args/append_prompt.rs`
```
//! SA-030（REQ-030 FR-030-04、05）：`--append-system-prompt-file`。

use super::Args;

/// 換行字元。
const NEWLINE: char = 10u8 as char;

/// 讀取檔案並併入 `append_system_prompt`：檔案內容在前、旗標文字在後，中間空一行。
/// 檔案無法讀取時以結束碼 1 結束。須在 `--worktree` 切換目錄之前呼叫，相對路徑才以啟動目錄解析。
pub(crate) fn resolve_file(args: &mut Args) {
    let Some(path) = args.append_system_prompt_file.take() else { return };
    let Ok(file) = std::fs::read_to_string(&path) else {
        eprintln!("Error: Append system prompt file not found: {}", path.display());
        std::process::exit(1);
    };
    args.append_system_prompt = Some(match args.append_system_prompt.take() {
        Some(text) => format!("{}{NEWLINE}{NEWLINE}{text}", file.trim_end_matches(NEWLINE)),
        None => file,
    });
}
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa030_append_prompt_file.rs`
```
//! SA-030（REQ-030 AC-030-05、07～09）：`--append-system-prompt-file` 與重複的附加旗標。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Sandbox};
use serde_json::Value;

/// 以 `-p` 執行；回傳結束碼、stderr 與各請求的 system 文字。
fn run(s: &Sandbox, args: &[&str]) -> (Option<i32>, String, Vec<String>) {
    let (port, bodies) = start_stub();
    let out = s.command(port).args(args).args(["-p", "go"]).output().expect("spawn ommd");
    let text = |b: &Value| match &b["system"] {
        Value::Array(blocks) => blocks.iter().filter_map(|x| x["text"].as_str()).collect(),
        other => other.as_str().unwrap_or_default().to_string(),
    };
    let systems = bodies.lock().unwrap().iter().filter(|b| b["messages"].is_array()).map(text).collect();
    (out.status.code(), String::from_utf8_lossy(&out.stderr).into_owned(), systems)
}

/// 檔案內容為一行 `FILE-MARK`，含檔尾換行。
fn sandbox() -> (Sandbox, String) {
    let s = Sandbox::without_servers();
    s.put("proj/ap.txt", format!("FILE-MARK{}", 10u8 as char));
    let path = s.path("proj/ap.txt");
    (s, path)
}

#[test]
fn file_is_appended_after_the_default_prompt() {
    let (s, path) = sandbox();
    for file in [path.as_str(), "ap.txt"] {
        let (code, stderr, systems) = run(&s, &["--append-system-prompt-file", file]);
        assert_eq!(code, Some(0), "{stderr}");
        let base = systems[0].find("You are ommd").expect("缺預設內容");
        assert!(systems[0].find("FILE-MARK").is_some_and(|at| at > base), "{}", systems[0]);
    }
}

/// 檔案在前、文字在後，與參數順序無關。
#[test]
fn file_comes_before_text() {
    let (s, path) = sandbox();
    let nl = 10u8 as char;
    let expected = format!("{nl}{nl}FILE-MARK{nl}{nl}TEXT-MARK");
    let (file, text) = (["--append-system-prompt-file", path.as_str()], ["--append-system-prompt", "TEXT-MARK"]);
    for args in [[file, text].concat(), [text, file].concat()] {
        let (code, stderr, systems) = run(&s, &args);
        assert_eq!(code, Some(0), "{stderr}");
        assert!(systems[0].contains(&expected), "{args:?} {}", systems[0]);
    }
}

#[test]
fn last_repeated_flag_wins() {
    let (s, _) = sandbox();
    let (code, stderr, systems) = run(&s, &["--append-system-prompt", "FIRST-MARK", "--append-system-prompt", "LAST-MARK"]);
    assert_eq!(code, Some(0), "{stderr}");
    assert!(systems[0].contains("LAST-MARK") && !systems[0].contains("FIRST-MARK"), "{}", systems[0]);
}

#[test]
fn missing_file_stops_before_any_request() {
    let (s, _) = sandbox();
    let (code, stderr, systems) = run(&s, &["--append-system-prompt-file", "/nonexistent"]);
    assert_eq!(code, Some(1), "{stderr}");
    assert!(stderr.contains("Error: Append system prompt file not found: /nonexistent"), "{stderr}");
    assert!(systems.is_empty(), "不得送出請求");
}
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（2 處，用 Edit）

1. 舊：
```
mod apply;
```
新：
```
pub(crate) mod append_prompt;
mod apply;
```

2. 舊：
```
    /// Append custom text to the system prompt
    #[arg(long)]
    pub(crate) append_system_prompt: Option<String>,
```
新：
```
    /// Append custom text to the system prompt
    #[arg(long, overrides_with = "append_system_prompt")]
    pub(crate) append_system_prompt: Option<String>,
    /// Append the contents of a file to the system prompt (before the `--append-system-prompt` text)
    #[arg(long, value_name = "PATH", hide = true, overrides_with = "append_system_prompt_file")]
    pub(crate) append_system_prompt_file: Option<PathBuf>,
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup.rs`（1 處，用 Edit）

1. 舊：
```
    apply_debug(args);
    oh_my_moda_config::path_rules::set_session_root();
```
新：
```
    apply_debug(args);
    crate::args::append_prompt::resolve_file(args);
    oh_my_moda_config::path_rules::set_session_root();
```

## 步驟 5：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^- `OMMD_DEBUG=1`：每個回合}{- `--append-system-prompt-file <路徑>` 從檔案讀取要附加的內容，v0.11.0 起可用（尚未出版，SA-030）。與 `--append-system-prompt` 並用時，檔案內容在前。檔案無法讀取時結束碼 1，不送出請求。$n- 重複指定 `--append-system-prompt` 時，以最後一個為準（v0.11.0 起，尚未出版）。之前的版本會回報錯誤。$n- `OMMD_DEBUG=1`：每個回合}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd diff --stat docs/usage.md`，應為 2 行新增。

## 步驟 6：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd status --short`（應為 3 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd commit -m 'SA-030: 新增 --append-system-prompt-file（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-030-swe-ommd show --stat HEAD`（應為 5 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-030-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
ea98b355bedc66d49f47a106cc465ab3243f163e

status --short: （無輸出）
show --stat HEAD：
commit ea98b355bedc66d49f47a106cc465ab3243f163e
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 03:42:29 2026 +0800

    SA-030: 新增 --append-system-prompt-file（試跑）

 docs/usage.md                                      |  2 +
 oh-my-moda/crates/oh-my-moda-cli/src/args.rs       | 6 +-
 .../oh-my-moda-cli/src/args/append_prompt.rs       | 20 +++++
 oh-my-moda/crates/oh-my-moda-cli/src/setup.rs      | 1 +
 .../tests/sa030_append_prompt_file.rs              | 71 ++++
 5 files changed, 99 insertions(+), 1 deletion(-)

未跑測試。
