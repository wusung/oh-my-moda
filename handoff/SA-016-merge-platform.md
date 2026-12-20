**Task ID:** SA-016
**PR:** #495 https://github.com/wusung/oh-my-moda/pull/495
**分支：** SA-016-swe-20261965
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-016-swe-20261965
**Head：** 1cd1a884b88a089d55f48de4e71d1270fa11ab41
**標題：** Redo 新增 --debug [filter]／-d／--debug-file 與 /debug 狀態
**開立：** task_pr.py 2026-12-20 12:38:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-016（Redo）
**分支:** SA-016-swe-20261965
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-016-swe-20261965
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-016-swe-20261965.md
**REQ:** docs/requirements/sa/REQ-016-debug.md；驗收檔 docs/acceptance/SA-016.md

## Commits（main..HEAD）
```
1cd1a884b SA-016: Redo 新增 --debug [filter]／-d／--debug-file 與 /debug 狀態
```

## 根因
`--debug`／`-d`／`--debug-file` 從未加入 clap `Args`（exit 2：unexpected argument）；`classifier.rs` 的 `DebugSink`／`set_debug_sink` 無任何呼叫端；無類別過濾、無狀態查詢。

## 逐條對應退回原因
| 驗收 # | 退回原文 | 修正 | 證據 |
|---|---|---|---|
| 1 | `ommd --debug --print "test"` → unexpected argument '--debug' | 新增 `-d, --debug [filter]`；偵錯行 `<時間> [DEBUG] [<類別>] <訊息>` 寫 stderr（startup／hooks／mcp 類別） | `debug_flag_is_accepted_and_logs_to_stderr`、`short_d_flag_enables_debug`；實跑輸出含 `[DEBUG] [startup]`、`[DEBUG] [mcp]`、`[DEBUG] [hooks]` |
| 2 | `--debug=hooks,mcp` → unexpected argument | 包含式過濾 | `include_filter_hides_other_categories`；實跑只剩 `[hooks]`／`[mcp]` 行 |
| 3 | `--debug='!hooks,!mcp'` → unexpected argument | 排除式過濾；混用包含與排除→警告並顯示全部（NFR-016-03） | `exclude_filter_keeps_other_categories`、`mixed_filter_warns_and_shows_all`；實跑只剩 `[startup]` 行 |
| 4 | `--debug-file /tmp/debug.log` → unexpected argument | 新增 `--debug-file <path>`（附加寫入、自動建立上層目錄；無法開啟→exit 1）；分類器既有 DebugSink 同時改寫此檔 | `debug_file_writes_log_and_implies_debug`、`unwritable_debug_file_fails` |
| 5 | 日誌檔未建立 | `--debug-file` 隱式啟用偵錯模式；偵錯行只寫檔、不寫 stderr | 同上；實跑 /tmp/sa016-debug.log 有 5 行、stderr 0 行 |
| 6 | 未測試（指令未知） | `/debug`（互動 slash command，列入 /help）與 `ommd -p "/debug"`（本地處理、不送模型）顯示：啟用與否、Filter、Output | `debug_flag_is_accepted…`、`without_debug_status_is_disabled_and_quiet`、單元 `status_text_reports_filter_and_output` |

## 驗收條件（QA 重測指令）
- `ommd --debug --print "test"`：stderr 有 `[DEBUG] [startup]`／`[mcp]`／`[hooks]` 行
- `ommd --debug=hooks,mcp --print "test"`：只有 `[hooks]`、`[mcp]` 行
- `ommd --debug='!hooks,!mcp' --print "test"`：只有 `[startup]` 行
- `ommd --debug-file /tmp/debug.log --print "test"`：檔案建立且非空，stderr 無 `[DEBUG]`
- `ommd --debug=hooks,mcp -p "/debug"`：`Debug mode: enabled`／`Filter: only hooks, mcp`／`Output: stderr`；不帶旗標為 `Debug mode: disabled`

## 測試
- `cargo check --workspace --tests`：通過
- `cargo test -p oh-my-moda-cli --test sa016_debug`：`test result: ok. 8 passed; 0 failed`
- `cargo test -p oh-my-moda-config debug::`：`test result: ok. 6 passed; 0 failed`
- `cargo test --workspace --no-fail-fast`：112 個 test result ok；唯一失敗 `d018_input_echo`（2 項 PTY 20s 逾時，未使用 debug 旗標），單獨重跑 `test result: ok. 4 passed; 0 failed` → 判定為全套負載下計時不穩，非本改動
- `scripts/py/module_lint.py`：`MODULE-LINT OK 410`（main.rs、async_main、default::run 行數未增加）

## 未做
- 無（驗收檔未列屬其他任務的條件）。`api`／model 請求類別未加：`loop_.rs` 在模組基準內不可變大，需另開拆檔單。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #495 515e2fc014711397c2e63fe821a5bb76eb662af8（pr_merge.py）
