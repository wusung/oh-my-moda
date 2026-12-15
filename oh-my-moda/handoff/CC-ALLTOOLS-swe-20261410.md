# 交接單執行紀錄：CC-ALLTOOLS swe（AC-250-R04 #2 修正）

**Task ID:** CC-ALLTOOLS-swe-20261410
**Branch:** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh/oh-my-moda
**來源:** docs/acceptance/CC-ALLTOOLS.md QA 實測（2026-12-14 22:57:15）：AC-250-R04 #2 `--tools "bogus"` ❌，QA-ACCEPTANCE FAIL（待 PM 判定）；REQ-250 NFR-250-02 要求 `--tools` 解析錯誤（未知工具名）必須在第一次模型呼叫前失敗（exit 2，stderr 列有效名稱）。
**交接單狀態：** 起始時 handoff/CC-ALLTOOLS-swe-20261410.md 不存在；下列內容為本次執行完畢後的紀錄。

## 問題

`ommd --tools "bogus"`：
- `--tools ""` 已正確拒絕（clap `parse_tools` 回 Err "--tools requires at least one tool name"，exit 2；R04-1 已通過）。
- 未知工具名 `bogus` 在 `crates/oh-my-moda-cli/src/tools.rs` `register_effective_tools` 的 `_ => { // Unknown tool - ignore }` 分支被靜默忽略，程式繼續至互動模式缺 prompt 處理，印出「ommd: no prompt given and stdin is not a terminal...」，未列出有效工具名，不符合 AC-250-R04（stderr 須列 Read/Write/Edit 等有效名稱、exit 2）。

## 已變更的檔案

1. `crates/oh-my-moda-cli/src/args.rs`（+28 行）
   - 新增 `VALID_TOOL_NAMES`：`register_effective_tools` 實際註冊的工具名清單（bash/read/write/edit/fs/glob/grep/webfetch/agent/memory/mcp/create_subagent/.../enter_plan_mode/exit_plan_mode），不含特別展開值 "default"。
   - 新增 `validate_tools_arg(&Option<Vec<String>>) -> Result<(), String>`：`None`／有效名稱（不區分大小寫）／"default" 通過；含未知工具名時回傳 Err，訊息已列出有效名稱（Bash, Read, Write, Edit, Glob, Grep, WebFetch, ...）。
2. `crates/oh-my-moda-cli/src/main.rs`（+7 行）
   - `Args::parse_from` 後立即呼叫 `validate_tools_arg`；Err 則印至 stderr 並 `exit 2`。發生在 tokio 執行緒與首次模型呼叫之前（滿足 NFR-250-02）。
3. `crates/oh-my-moda-cli/src/tests.rs`（+20 行）
   - 新增 `validate_tools_arg_accepts_none_and_valid_names`、`validate_tools_arg_rejects_unknown_names`（測試不碰實作檔，依模組化規約置於 crate 的 tests.rs）。

## 測試結果

```
$ cargo check --workspace --tests
    Finished (dev profile)                         # 無新錯誤；顯示警告皆為預先存在（app.rs unused_mut、plugin/validate.rs unreachable、setup.rs dead_code）

$ cargo test --workspace --no-fail-fast
    # 整個工作區測試通過，唯
    # -p oh-my-moda-cli --test d018_input_echo 的 2 個 pty 終端測試失敗
    # (d018_pretyped_input_not_double_echoed / d018_backspace_edits_line)：
    # 本環境無實體 tty（prompt never appeared），與本改動無關，屬預先存在的環境限制。

$ cargo test -p oh-my-moda-cli validate_tools_arg
test tests::validate_tools_arg_accepts_none_and_valid_names ... ok
test tests::validate_tools_arg_rejects_unknown_names ... ok
test result: ok. 2 passed

$ bash tests/acceptance/CC-ALLTOOLS.sh /tmp/cc-alltools-sb target/debug/ommd
=== CC-ALLTOOLS qa 驗收（REQ-250，AC-250-R04 為行為要點）===
PASS R04-1 --tools '' exit 2，訊息含 requires at least one tool name
PASS R04-2 --tools "bogus" exit 2 且 stderr 列有效工具名
PASS R01 REQ-250 §2 總表列齊 9 種內建工具
PASS R03 REQ-250 §4 工具非預設啟用
=== CC-ALLTOOLS qa 驗收結束 ===
QA-ACCEPTANCE OK
exit=0
```

## 結論

AC-250-R04 #2 已修正：`--tools "bogus"` 現在 exit 2，且 stderr 列出有效工具名（Read、Write、Edit …）；`--tools ""` 保持 exit 2。CC-ALLTOOLS qa 驗收由 FAIL 改為 QA-ACCEPTANCE OK。

## 後續（未在此 worktree 做）

- 未執行 `cargo build`：cargo-gate 閘門（使用者 2026-12-10）限制本地只跑 check/test，二進位檔以 CI release-bin artifact 為準，CI 是合併的最終判定（docs/bootstrap/regress-0615ce64.md 同樣記載此機制）。
- **尚未 commit / 未 push**：依規定（Git Commit Authorship 與專案 commit 政策）非使用者明示指示不 commit。工作樹有上述 3 檔變更（+65 行），可隨時提交。
- 如需併入：以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open CC-ALLTOOLS-swe-20261410` 開／更新 PR；合併由 `pr-merge.sh` 執行，不由本 swe 自行合併（參見 feedback-no-self-merge）。
