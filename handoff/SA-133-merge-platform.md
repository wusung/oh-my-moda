**Task ID:** SA-133
**PR:** #473 https://github.com/wusung/oh-my-moda/pull/473
**分支：** SA-133-swe-20261931
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-133-swe-20261931
**Head：** b347c562eb62d818aaf4c66dfa2b0f7456fbde7c
**標題：** SA-133: -p auto mode 無法核實動作時失敗結束
**開立：** task_pr.py 2026-12-20 13:06:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-133（REQ-124-print-auto-mode-unchecked-action）
**分支：** SA-133-swe-20261931
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-133-swe-20261931
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-133-swe-20261975.md（第二次修正輪；前輪 SA-133-swe-20261958.md，原單 SA-133-swe-20261931.md）

## 本次修正（2026-12-20 swe-20261975）
- 退回原因：PR #473（head 6e5396788）再次與 main 衝突（handoff/SA-133-verify-fail.md「重驗」節，分類實作缺陷）。
- 處置：`git merge main`（main 9664f6685，不 rebase）。唯一衝突在 `scripts/module-baseline.json` 的 `commands/default.rs::run`：本分支 278、main 286（main 另有任務下修 287→286）。merge 後 `module_lint.py` 實測 277（兩邊縮減疊加），基準寫 277，`MODULE-LINT OK 415`。程式碼自動合併無衝突，無其他行為改動。
- 筆記：`docs/notes/swe/SA-133.md`（與 merge 同一 commit）。

## 前輪修正（2026-12-20 swe-20261958）
- 退回原因：PR #473 與 main 衝突（handoff/SA-133-verify-fail.md，分類實作缺陷）。
- 處置：`git merge main`（main 6e0e45dfa，不 rebase）。唯一衝突在 `oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs:8`：main 新增 `mod print_permissions;`（REQ-013）與本分支 `mod unchecked_action;` 同位置，兩者都保留並依字母序排列；第 153 行 `print_permissions::handle` 與第 223 行 `unchecked_action::finish` 均在。無其他行為改動。
- 筆記：`docs/notes/swe/SA-133.md`（與 merge 同一 commit）。

## Commits
```
b347c562e SA-133: merge main，解 module-baseline.json default.rs::run 衝突（實測 277）
6e5396788 SA-133: merge main，解 commands/default.rs mod 宣告衝突
9058c026c SA-133: -p auto mode 無法核實動作時以失敗結束（REQ-124）
```

## 測試（本輪 merge 後）
- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：passed=1587 failed=2；sa133 5/5 ok。失敗 2 項同前輪：`d018_input_echo` 的 `d018_backspace_edits_line`、`d018_pretyped_input_not_double_echoed`（PTY 逾時，主機 load 19～25）。`cargo test -p oh-my-moda-cli --test d018_input_echo -- --test-threads=1` 連跑 3 次皆 `test result: ok. 4 passed; 0 failed`。本分支對 `d018_input_echo.rs`、`interactive.rs` 無改動（`git diff main --stat` 為空）。CI 為最終判定。
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 415`

## 改動（原 PR 內容，未變）
- `oh-my-moda/crates/oh-my-moda-agent/src/unchecked_action.rs`（新）：行程層級記錄第一筆無法核實的動作；`CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR` 真值判斷（1/true/yes/on）；單元測試在 `unchecked_action/tests.rs`。
- `oh-my-moda/crates/oh-my-moda-agent/src/classifier.rs`：`classifier_gate` 包一層，`ClassifierDecision::Failed` 時記錄；原邏輯移到 `classifier_gate_inner`，不改判定。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/default/unchecked_action.rs`（新）：`-p` 成功路徑收尾 `finish`；有記錄且未停用 → json/stream-json result `is_error:true`、`subtype:error_during_execution`、`errors:["auto mode could not verify action <tool>: <分類器訊息>"]`；text 回答照印、訊息寫 stderr；退出碼 1。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`：Ok 分支改呼叫 `finish`；`run` 287→278 行。
- `scripts/module-baseline.json`：`default.rs::run` 基準下修 287→278（本輪 merge main 後實測 277）。
- `oh-my-moda/crates/oh-my-moda-cli/tests/sa133_unchecked_action.rs`（新）：127.0.0.1 SSE/JSON mock，HOME／記憶／工作目錄皆 tempdir。

## AC 對照
| 條目 | 實作 | 測試 |
|---|---|---|
| FR-124-01 | classifier.rs、default/unchecked_action.rs | `sa133_a_json_unchecked_action_fails_run`、`sa133_a_stream_json_unchecked_action_fails_run`、`sa133_a_text_unchecked_action_exit_1_with_signal` |
| FR-124-02 | unchecked_action.rs | `sa133_b_env_opt_out_restores_previous_behavior`、`unchecked_action::tests::truthy_values` |
| FR-124-03 | 只有 `-p` 路徑讀記錄；互動迴圈不讀 | 互動路徑未改動 |
| FR-124-04 | `errors`／stderr 帶 "auto mode could not verify action" 與工具名 | sa133_a_json、sa133_a_text |
| FR-124-05 | 分類器只在 auto mode 呼叫 | `sa133_c_auto_mode_off_does_not_trigger` |
| NFR-124-01／AC-124-05 | text／json／stream-json 退出碼都是 1 | sa133_a_* 三項 |
| NFR-124-02 | 不新增網路請求 | — |
| NFR-124-03 | 只改 result 信封與退出碼 | sa133_a_stream_json |

## 未做項目
- 退回檔無「屬其他任務／阻塞於其他 REQ」條件，無未做項。

## 備註（回報 lead）
- `-p` 路徑原本不吃 `--permission-mode`；main 新合入的 `print_permissions`（REQ-013）是否已補上不在本單範圍，未改動。
- 無法核實的動作仍 fail-closed 拒絕，回合走完後才轉成失敗狀態；設停用環境變數也不會改成放行。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #473 9640736645eea38741bccbfcc70042983ffa738a（pr_merge.py）
