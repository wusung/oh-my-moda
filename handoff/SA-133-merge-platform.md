**Task ID:** SA-133
**PR:** #473 https://github.com/wusung/oh-my-moda/pull/473
**分支：** SA-133-swe-20261931
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-133-swe-20261931
**Head：** 9058c026c4a8e3122e6aa9c334c6f33cb5024b46
**標題：** SA-133: -p auto mode 無法核實動作時失敗結束
**開立：** task_pr.py 2026-12-20 09:51:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-133（REQ-124-print-auto-mode-unchecked-action）
**分支：** SA-133-swe-20261931
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-133-swe-20261931
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-133-swe-20261931.md

## Commits
```
9058c026c SA-133: -p auto mode 無法核實動作時以失敗結束（REQ-124）
```

## 改動
- `oh-my-moda/crates/oh-my-moda-agent/src/unchecked_action.rs`（新）：行程層級記錄第一筆無法核實的動作（`record`:39、`take_failure`:65）；`CLAUDE_CODE_DISABLE_UNCHECKED_ACTIONS_ERROR` 真值判斷（`is_truthy`:52，接受 1/true/yes/on）；單元測試在 `unchecked_action/tests.rs`。
- `oh-my-moda/crates/oh-my-moda-agent/src/classifier.rs:276`：`classifier_gate` 包一層，分類器失敗（`ClassifierDecision::Failed`）時記錄；原邏輯移到 `classifier_gate_inner`，不改判定。`loop_.rs` 未改動。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/default/unchecked_action.rs`（新）：`-p` 成功路徑收尾 `finish`:13；有記錄且未停用 → json/stream-json result `is_error:true`、`subtype:error_during_execution`、`errors:["auto mode could not verify action <tool>: <分類器訊息>"]`（:18）；text 回答照印、訊息寫 stderr（:24）；退出碼 1（:29）。
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs:222`：Ok 分支改呼叫 `finish`；`run` 287→278 行。
- `scripts/module-baseline.json`：`default.rs::run` 基準下修 287→278（`--write-baseline`）。
- `oh-my-moda/crates/oh-my-moda-cli/tests/sa133_unchecked_action.rs`（新）：127.0.0.1 SSE/JSON mock，HOME／記憶／工作目錄皆 tempdir。

## AC 對照
| 條目 | 實作 | 測試 |
|---|---|---|
| FR-124-01 | classifier.rs:286、default/unchecked_action.rs:13-29 | `sa133_a_json_unchecked_action_fails_run`、`sa133_a_stream_json_unchecked_action_fails_run`、`sa133_a_text_unchecked_action_exit_1_with_signal` |
| FR-124-02 | unchecked_action.rs:52-68 | `sa133_b_env_opt_out_restores_previous_behavior`（`1`、`true`）、`unchecked_action::tests::truthy_values` |
| FR-124-03 | 只有 `-p` 路徑讀記錄（default.rs:222）；互動迴圈不讀 | 互動路徑未改動 |
| FR-124-04 | `errors` 欄位／stderr 帶 "auto mode could not verify action" 與工具名 | sa133_a_json（errors 含 signal 與 bash）、sa133_a_text（stderr） |
| FR-124-05 | 分類器只在 auto mode 呼叫 | `sa133_c_auto_mode_off_does_not_trigger` |
| NFR-124-01／AC-124-05 | text／json／stream-json 退出碼都是 1 | sa133_a_* 三項 |
| NFR-124-02 | 不新增網路請求，只用分類器既有結果 | — |
| NFR-124-03 | 只改 result 信封與退出碼 | sa133_a_stream_json（前面的 assistant 事件仍在） |

## 測試
- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：exit 0，failed=0（sa133 5/5、unchecked_action unit 2/2）
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 376`
- 在舊碼上會 FAIL：暫時還原 `default.rs`、`classifier.rs` 後跑新測試，sa133_a_json／a_stream_json／a_text FAILED（3 failed）；b、c 是回歸保護，舊碼也通過。

## 備註（回報 lead）
- `-p` 路徑不吃 `--permission-mode`（只在 interactive.rs:106 套用），所以 `-p` 要開 auto mode 只能在 settings 設 `permissions.mode: "Auto"`。屬既有缺口，不在本單範圍，未改動。
- 無法核實的動作仍照 fail-closed 拒絕且回合會走完，結束時才轉成失敗狀態；設了停用環境變數也不會改成放行。
