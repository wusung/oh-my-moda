# SA-031（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** SA-031（Medium）的一部分：`--output-format` 的非法值與互動模式（REQ-031 FR-031-06、07，REQ-012 FR-012-09）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd`（分支 `SA-031-swe-ommd`，已建好）。

## 需求
- `--output-format` 的值不是 `text`、`json`、`stream-json` 時，印出可用的值，結束碼 1，不送出請求。
- 互動模式忽略 `--output-format`，不再以結束碼 2 結束。
- 不做：`--input-format`、stdin 與位置參數合併、`stream-json` 未加 `--verbose` 的提示。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 7 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa031_output_format.rs`
```
//! SA-031（REQ-031 AC-031-11、12）：`--output-format` 的非法值與互動模式。
#![cfg(target_os = "linux")]

#[allow(dead_code)]
#[path = "d179_broken_settings_mcp/harness.rs"]
mod harness;

use harness::{start_stub, Sandbox};

/// 執行一次；回傳結束碼、stdout、stderr 與對話請求數。stdin 為空。
fn run(args: &[&str]) -> (Option<i32>, String, String, usize) {
    let s = Sandbox::without_servers();
    let (port, bodies) = start_stub();
    let out = s.command(port).args(args).env("OMMD_TRUST_WORKSPACE", "1").output().expect("spawn ommd");
    let sent = bodies.lock().unwrap().iter().filter(|b| b["messages"].is_array()).count();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (out.status.code(), text(&out.stdout), text(&out.stderr), sent)
}

#[test]
fn invalid_value_exits_1_without_a_request() {
    for value in ["yaml", "JSON", ""] {
        let (code, _, stderr, sent) = run(&["-p", "go", "--output-format", value]);
        let expected = format!("error: option '--output-format <format>' argument '{value}' is invalid. Allowed choices are text, json, stream-json.");
        assert_eq!((code, sent), (Some(1), 0), "{value:?} {stderr}");
        assert!(stderr.contains(&expected), "{value:?} {stderr}");
    }
}

/// 互動模式忽略 `--output-format`：照常對話，輸出不是 JSON。
#[test]
fn interactive_mode_ignores_the_flag() {
    for value in ["text", "json", "stream-json"] {
        let (code, stdout, stderr, sent) = run(&["--output-format", value, "hello"]);
        assert_eq!((code, sent), (Some(0), 1), "{value} {stderr}");
        assert!(stdout.contains("done") && stdout.contains("Goodbye!"), "{value} {stdout}");
        assert!(!stdout.contains("session_id") && !stderr.contains("--output-format"), "{value} {stdout} {stderr}");
    }
}
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args/parse.rs`（1 處，用 Edit）

1. 舊：
```
/// Parse the --permission-prompt-tool value
```
新：
```
/// Parse the --output-format value. Invalid values exit 1 with the allowed choices
/// (REQ-012 FR-012-09, CC parity; clap's own usage errors exit 2).
pub(crate) fn parse_output_format(s: &str) -> Result<String, String> {
    if !["text", "json", "stream-json"].contains(&s) {
        eprintln!("error: option '--output-format <format>' argument '{s}' is invalid. Allowed choices are text, json, stream-json.");
        std::process::exit(1);
    }
    Ok(s.to_string())
}

/// Parse the --permission-prompt-tool value
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/args.rs`（2 處，用 Edit）

1. 舊：
```
pub(crate) use self::parse::{parse_permission_mode,
```
新：
```
pub(crate) use self::parse::{parse_output_format, parse_permission_mode,
```

2. 舊：
```
    /// Output format for --print mode: text (default), json, or stream-json (JSONL events)
    #[arg(long, value_name = "FORMAT", default_value = "text", value_parser = ["text", "json", "stream-json"])]
```
新：
```
    /// Output format for --print mode: text (default), json, or stream-json (JSONL events); ignored in interactive mode
    #[arg(long, value_name = "FORMAT", default_value = "text", value_parser = parse_output_format)]
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/main.rs`（1 處，用 Edit）

1. 舊：
```
    if args.output_format != "text" && !args.print {
        eprintln!("--output-format requires --print");
        std::process::exit(2);
    }
```
新：整行刪除，不留空行。

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/sa012_output_format.rs`（3 處，用 Edit）

1. 舊：
```
#[test]
fn sa012_output_format_requires_print() {
    let (port, _reqs) = start_sse_mock(vec![]);
    let url = format!("http://127.0.0.1:{}", port);
    let (code, _stdout, stderr) = run(base_command("fmt-requires-print", &url)
        .arg("--output-format")
        .arg("json"));
    assert_eq!(code, 2);
    assert!(
        stderr.contains("--output-format requires --print"),
        "stderr was: {stderr}"
    );
}
```
新：整行刪除，不留空行。

2. 舊：
```
fn sa012_invalid_output_format_exits_2() {
```
新：
```
fn sa012_invalid_output_format_exits_1() {
```

3. 舊：
```
        .arg("yaml"));
    assert_eq!(code, 2);
```
新：
```
        .arg("yaml"));
    assert_eq!(code, 1);
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d114_dialog.rs`（2 處，用 Edit）

1. 舊：
```
    let cases: [&[&str]; 6] = [
        &["--max-turns"
```
新：
```
    let cases: [&[&str]; 5] = [
        &["--max-turns"
```

2. 舊：
```
        &["--output-format", "stream-json", "hi"],
```
新：整行刪除，不留空行。

## 步驟 7：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 'BEGIN{$n=chr(10)} s{^### --no-chrome 選項}{### --output-format 旗標（SA-031）$n${n}指定 `-p` 的輸出格式：`text`（預設）、`json` 或 `stream-json`。以下行為從 v0.11.0 起適用（尚未出版）：$n$n- 其他值會回報錯誤並列出可用的值，結束碼 1，不送出請求。之前的版本是結束碼 2。$n- 互動模式會忽略這個旗標。之前的版本會回報錯誤，結束碼 2。$n$n（對應 SA-031 / REQ-031）$n$n### --no-chrome 選項}' /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd diff --stat docs/usage.md`，應為 9 行新增。

## 步驟 8：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd status --short`（應為 6 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd commit -m 'SA-031: --output-format 非法值與互動模式對齊 CC（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd show --stat HEAD`（應為 7 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-031-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

commit 8c7a6f0e539272918226d8362cd5de70f68becf2，step 4 status：無輸出；show --stat：7 個檔。未跑測試。



## 退回修正 1
檢查 commit 8c7a6f0e5 發現一個錯誤：main.rs 刪除區塊時多刪了下一行，無法編譯。依序用 Bash 逐字執行，每項貼原始輸出。

1. 補回第 133 行。執行：
```
perl -pi -e 's#^$#    if args.forward_subagent_text && !(args.print && args.output_format == "stream-json") {# if $. == 133' /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/main.rs
```
2. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd diff`，應只有 1 個檔、1 行修改（空白行換成 `if args.forward_subagent_text ...`）。
3. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd commit -am 'SA-031: 補回誤刪的 forward-subagent-text 判斷（試跑）'`
4. 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-031-swe-ommd log --oneline -2`，在畫面回報結果後結束。不要跑測試，不要改其他檔案。
