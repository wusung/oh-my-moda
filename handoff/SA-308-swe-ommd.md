# SA-308（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-308（Low）的第一步：`--config` 顯示棄用提示；不移除旗標。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-308-swe-ommd`（分支 `SA-308-swe-ommd`，已建好）。

## 需求
- 使用 `--config` 時，stderr 顯示一行棄用提示，指向 `--settings`；其他行為不變。
- `--help` 標明已棄用。
- 沒有使用 `--config` 時不顯示。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 4 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-308-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa308_config_deprecated.rs`
```
//! SA-308（REQ-022 OQ-A）：`--config` 已棄用，仍可使用。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Sandbox};
use serde_json::json;

const NOTICE: &str = "--config is deprecated";

/// 以 `-p` 執行；回傳 stdout、stderr 與請求使用的模型。
fn run(args: &[&str]) -> (String, String, String) {
    let s = Sandbox::without_servers();
    s.put("proj/c.json", json!({"model": "from-config"}));
    let (port, bodies) = start_stub();
    let out = s.command(port).args(["-p", "go"]).args(args).output().expect("spawn ommd");
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    assert!(out.status.success(), "{}", text(&out.stderr));
    let bodies = bodies.lock().unwrap();
    let request = bodies.iter().find(|b| b["messages"].is_array()).expect("應送出對話請求");
    (text(&out.stdout), text(&out.stderr), request["model"].as_str().unwrap_or_default().to_string())
}

#[test]
fn config_still_works_with_one_notice() {
    let (stdout, stderr, model) = run(&["--config", "c.json"]);
    assert_eq!(model, "from-config");
    assert_eq!(stdout.trim(), "done");
    assert_eq!(stderr.matches(NOTICE).count(), 1, "{stderr}");
    assert!(stderr.contains("--settings"), "{stderr}");
}

#[test]
fn no_notice_without_the_flag() {
    let (_, stderr, model) = run(&[]);
    assert_eq!(model, "stub");
    assert!(!stderr.contains(NOTICE), "{stderr}");
}

#[test]
fn help_marks_the_flag_as_deprecated() {
    let out = Sandbox::without_servers().cli(&["--help"]);
    let help = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(help.contains("Deprecated: use --settings"), "{help}");
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-308-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/setup.rs`（1 處，用 Edit）

1. 舊：
```
    if let Some(path) = args.config.as_deref() {
        match load_config_file(path) {
```
新：
```
    if let Some(path) = args.config.as_deref() {
        eprintln!("ommd: warning: --config is deprecated and will be removed in a future release; use --settings <file-or-json> instead"); // SA-308
        match load_config_file(path) {
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-308-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（1 處，用 Edit）

1. 舊：
```
    /// REQ-022: 載入 JSON/YAML 設定檔路徑；設定檔中的選項覆寫預設參數。
```
新：
```
    /// Deprecated: use --settings <file-or-json> instead. Loads options from a JSON or YAML file.
```

## 步驟 4：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^ommd 新增 `--config <path>` 選項}{**已棄用（SA-308）。** 請改用 `--settings <檔案或 JSON>`，設定鍵請依設定檔格式填寫。v0.11.0 起（尚未出版）使用 `--config` 會在 stderr 顯示一行棄用提示，行為不變；之後的版本會移除。$n${n}ommd 新增 `--config <path>` 選項}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-308-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-308-swe-ommd diff --stat docs/usage.md`，應為 2 行新增。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 5：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-308-swe-ommd status --short`（應為 3 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-308-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-308-swe-ommd commit -m 'SA-308: --config 顯示棄用提示（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-308-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-308-swe-ommd show --stat HEAD`（應為 4 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-308-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply

commit abd8940215bb9d91d1a110d74ec7729cf9c66a3f

第 4 項原始輸出：
```
commit abd8940215bb9d91d1a110d74ec7729cf9c66a3f
Author: wusung <twkoci@gmail.com>
Date:   Thu Dec 24 06:27:47 2026 +0800

    SA-308: --config 顯示棄用提示（試跑）

 docs/usage.md                                      |  2 +
 oh-my-moda/crates/oh-my-moda-cli/src/args.rs       |  2 +-
 oh-my-moda/crates/oh-my-moda-cli/src/setup.rs      |  1 +
 .../tests/sa308_config_deprecated.rs               | 47 ++++++++++++++++++++++
 4 files changed, 51 insertions(+), 1 deletion(-)
```

狀態：未跑測試。
