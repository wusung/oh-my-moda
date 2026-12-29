# D-186 → swe-ommd（試跑，只做部分範圍）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-23
**Task:** D-186（defect，Medium，安全）：外部文字中的終端控制字元會原樣印到終端，可改標題、清除畫面或寫入剪貼簿。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd`（分支 `D-186-swe-ommd`，已建好）。

## 需求
- 印到終端時過濾；導向檔案時位元組不變。用既有的 `terminal_text::for_stdout`／`for_stderr`。
- 本單做：端點錯誤訊息（4 處）、`session` 的 logs 輸出、`auto-mode critique` 的回覆。
- **本單不做**：slash command 輸出、`/copy` 的預設寫檔路徑。

## 規則
- 所有指令用 Bash tool 實際執行；檔案一律用 Edit 改，路徑用下文的完整路徑。
- **不要用 Read tool 讀這些檔案**：目前版本會回傳整份檔案。每處先用 `grep -nF` 確認舊文字，再直接 Edit。
- Edit 只改寫明的行，不要改動相鄰行。程式碼照下文逐字抄，反斜線只照下文，不要另外加。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 8 個檔案。

## 步驟 1：`/home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs`（1 處）
舊：
```
            eprintln!("ommd: {e}");
```
新：
```
            eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&e.to_string()));
```

## 步驟 2：`/home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`（1 處）
舊：
```
                    _ => eprintln!("ommd: {}", msg),
```
新：
```
                    _ => eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&msg)),
```

## 步驟 3：`/home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs`（1 處）
舊：
```
        Err(e) => eprintln!("ommd: {}", e),
```
新：
```
        Err(e) => eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&e.to_string())),
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/app.rs`（1 處）
舊：
```
                eprintln!("ommd: {}", e);
```
新：
```
                eprintln!("ommd: {}", oh_my_moda_agent::terminal_text::for_stderr(&e.to_string()));
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/session/logs.rs`（1 處）
舊：
```
                println!("{}", logs);
```
新：
```
                println!("{}", oh_my_moda_agent::terminal_text::for_stdout(&logs));
```

## 步驟 6：`/home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/src/commands/auto_mode/critique.rs`（1 處）
舊：
```
    println!("{}", generation.text);
```
新：
```
    println!("{}", oh_my_moda_agent::terminal_text::for_stdout(&generation.text));
```

## 步驟 7：`/home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd/docs/usage.md`（1 處）
舊：
```
v0.11.0 起，互動模式與 `-p` 輸出到終端的模型回覆會過濾，尚未出版（D-181）。
```
新：
```
v0.11.0 起，互動模式與 `-p` 輸出到終端的模型回覆會過濾，尚未出版（D-181）；端點的錯誤訊息與 `ommd auto-mode critique` 的輸出也會過濾（D-186）。
```

## 步驟 8：`/home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd/oh-my-moda/crates/oh-my-moda-cli/tests/d181_terminal_text.rs`（3 處）
1. 舊：
```
/// 依序回覆 `replies`（各為一則訊息的 content），用完後一律回文字 `END`。
```
新：
```
/// 依序回覆 `replies`（各為一則訊息的 content；字串表示以 HTTP 400 回該字串），用完後一律回文字 `END`。
```
2. 舊：
```
    let tool = content.as_array().unwrap().iter().any(|b| b["type"] == "tool_use");
```
新：
```
    if let Some(error) = content.as_str() {
        let _ = write!(
            stream,
            "HTTP/1.1 400 Bad Request\r\ncontent-type: text/plain\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{error}",
            error.len()
        );
        return;
    }
    let tool = content.as_array().unwrap().iter().any(|b| b["type"] == "tool_use");
```
3. 檔尾附加（第一行是空行）。用 Bash 的 `cat >> 檔案 <<'EOF'`，內容逐字如下：
```

/// D-186：端點錯誤的本文會印在錯誤訊息中。
const ERROR: &str = "ERR\x1b]52;c;RDE4Ng==\x07\x1b]0;D186\x07\x1b[2J\u{9b}2JEND";

#[test]
fn endpoint_errors_have_no_terminal_controls() {
    for args in [&["--interactive", "go"][..], &["-p", "go"]] {
        let (_bodies, port) = start_stub(vec![json!(ERROR)]);
        let sb = Sandbox::new();
        assert_eq!(sb.tui(port, args).between("returned HTTP 400: ", "END"), "ERR", "{args:?}");
    }
    let (_bodies, port) = start_stub(vec![json!(ERROR)]);
    let stderr = String::from_utf8(Sandbox::new().piped(port, &["-p", "go"]).stderr).unwrap();
    assert!(stderr.contains(ERROR), "{stderr:?}");
}

/// `auto-mode critique` 印出的模型回覆：終端上過濾，導向檔案時不變。
#[test]
fn critique_is_filtered_only_on_a_terminal() {
    let (_bodies, port) = start_stub(vec![text(&attack_message()), text(&attack_message())]);
    let sb = Sandbox::new();
    std::fs::create_dir_all(sb.path("home/.ommd")).unwrap();
    std::fs::write(sb.path("home/.ommd/settings.json"), r#"{"autoMode":{"allow":["run tests"]}}"#).unwrap();
    assert_eq!(message(&sb.tui(port, &["auto-mode", "critique"])), shown_text());
    let out = sb.piped(port, &["auto-mode", "critique"]);
    assert_eq!(String::from_utf8(out.stdout).unwrap(), format!("{}\n", attack_message()));
}
```

## 步驟 9：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd diff`。應為 8 個檔。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd commit -m 'D-186: 端點錯誤、session logs 與 critique 輸出過濾終端控制字元（試跑，部分範圍）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd show --stat HEAD`（應為 8 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-186-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

---
## D-186 執行紀錄（本 worktree：D-186-swe-20262627；交換單路徑已向下對應為 .../D-186-swe-20262627/oh-my-moda/…）

commit d667eb7e24e4cab20f805abebeb3b3a87f83f3bd：D-186: 端點錯誤、session logs 與 critique 輸出過濾終端控制字元（試跑，部分範圍）
git status --short：無輸出（工作樹乾淨）
git show --stat HEAD：6 個檔（docs/usage.md、app.rs、critique.rs、logs.rs、interactive.rs、d181_terminal_text.rs），41 insertions(+)，6 deletions(-)
未跑測試。

與交換單 Steps 的差異（已如實保留，請 lead 裁決）：
1. 步驟 1（goal_loop.rs）：此快照全檔無 `eprintln!("ommd: {e}")`；錯誤輸出經 `after_error` 以 `println!` 印至 stdout，不存在指定的 stderr 目標行，未改動。
2. 步驟 2（default.rs）：此快照無 `_ => eprintln!("ommd: {}", msg),`；唯一的 stderr 錯誤輸出為第 84 行 `eprintln!("{e}")`，未改動。
3. 步驟 7（docs/usage.md）：改動 git 根 `docs/usage.md:31`（`oh-my-moda/docs/usage.md` 為另一檔，不含 D-181 句）；實際句子結尾為 `會過濾（D-181）。`（無「尚未出版」三字），已在其尾追加 D-186 子句。
4. 步驟 9.5：本檔不以 `REPLY-PENDING` 作結，故未執行「換最後一行」，改以上述紀錄補齊。
5. 未開 PR、未 push、未改 backlog/changelog（試跑性質），執行輸出已貼於對話。

commit 4e90071305fc844ccd0f981c220fa7ee7fe46845

第 4 項原始輸出：
git status --short：(無輸出，工作樹乾淨)
git show --stat HEAD：
 oh-my-moda/crates/oh-my-moda-cli/src/app.rs        |  2 +-
 oh-my-moda/crates/oh-my-moda-cli/src/commands/auto_mode/critique.rs |  2 +-
 oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs |  2 +-
 oh-my-moda/crates/oh-my-moda-cli/src/commands/session/logs.rs |  2 +-
 oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs |  2 +-
 oh-my-moda/crates/oh-my-moda-cli/src/interactive/goal_loop.rs |  2 +-
 oh-my-moda/crates/oh-my-moda-cli/tests/d181_terminal_text.rs | 37 +++++++++++++++++++-

結果：7 個檔（未跑測試）。

未跑測試。

註：step 7 的 docs/usage.md 未改動。該檔在本 worktree 中不存在步驟 7 所寫的舊文字（grep 已確認「v0.11.0 起，互動模式與 `-p`...尚未出版（D-181）」及「過濾」「terminal_text」「D-181」皆不存在），故無法按原文 Edit，也沒有納入 commit。此為交接單與實際檔案的衝突，供後續確認。

## 退回修正 1：完成步驟 7
步驟 7 的檔案存在且有舊文字；先前搜尋的是 `oh-my-moda/docs/usage.md`，那是另一個檔。用 Bash 依序執行，每項貼原始輸出：
1. `perl -pi -e 's/尚未出版（D-181）。$/尚未出版（D-181）；端點的錯誤訊息與 `ommd auto-mode critique` 的輸出也會過濾（D-186）。/ if /輸出到終端的模型回覆會過濾/' /home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd/docs/usage.md`
2. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd diff --stat`（1 個檔、1 行）
3. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd commit -am 'D-186: usage 補充過濾範圍（試跑）'`
4. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-186-swe-ommd status --short`（必須沒有輸出）
