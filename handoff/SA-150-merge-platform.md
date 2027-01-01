**Task ID:** SA-150
**暫緩合併：** lead 審查不通過，見 SA-150-swe-20263041.md 最後一節（2027-01-02）
**PR:** #1231 https://github.com/wusung/oh-my-moda/pull/1231
**分支：** SA-150-swe-20263041
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-150-swe-20263041
**Head：** 7dade2431240716c6f79dcaf0c424db8936789f1
**標題：** SA-150: PreModelSwitch／PostModelSwitch hook
**開立：** task_pr.py 2027-01-02 07:00:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## SA-150 PR 1：PreModelSwitch／PostModelSwitch hook 事件

### 範圍（PR 1）
僅實作 `PreModelSwitch`／`PostModelSwitch` 兩個 hook 事件本身，含 payload、Pre 決策合併、Post 系統訊息／additionalContext 收集。`/model` 斜線命令與 stream-json `set_model` 的觸發點由後續 PR 補齊；`SessionStart` resume 欄位（FR-141-06）不在本 PR。

### 條文依據
唯一依據：`docs/requirements/sa/REQ-141-model-switch-hooks.md`（含末段實測節）。PM 已採用 FR-141-07、AC-141-06：Pre 逾時一律阻擋，fallback 不觸發。條文未定且實測節也沒有的項目：不自行發明，在交接單 Reply 逐項列出，照「不做」處理。

### 變更
- `crates/oh-my-moda-config/src/settings/hook_events.rs`：PreModelSwitch／PostModelSwitch 從 UNSUPPORTED 移到 SUPPORTED（依字母序），總數維持 35
- `crates/oh-my-moda-hooks/src/hook/pre_model_switch.rs`（新）：PreModelSwitchInput／PreModelSwitchDecision／PreModelSwitchOutcome、Hooks::has_pre_model_switch／run_pre_model_switch
- `crates/oh-my-moda-hooks/src/hook/post_model_switch.rs`（新）：PostModelSwitchInput／PostModelSwitchOutcome、Hooks::has_post_model_switch／run_post_model_switch（永不阻擋／不回滾）
- `crates/oh-my-moda-hooks/src/hook/pre_model_switch/tests.rs`（新）：20 個 sa150_* 單元測試
- `crates/oh-my-moda-hooks/src/hook/post_model_switch/tests.rs`（新）：11 個 sa150_* 單元測試
- `crates/oh-my-moda-hooks/src/hook.rs`：mod 註冊 + pub use（字母序）
- `crates/oh-my-moda-hooks/src/lib.rs`：pub use 新類型
- `crates/oh-my-moda-hooks/src/hook/matcher.rs`：PreModelSwitch／PostModelSwitch 比對臂（target＝to_model）
- `crates/oh-my-moda-cli/tests/it/sa150_model_switch.rs`（新）：CLI 整合測試 2 例
- `crates/oh-my-moda-cli/tests/it/main.rs`：mod sa150_model_switch（字母序）
- `docs/usage.md`：支援事件表新增兩列（v0.12.0 起，尚未出版）

### 不做（本 PR 範圍外）
- `/model` 與 stream-json `set_model` 觸發點（後續 PR）
- SessionStart resume 欄位（FR-141-06）

### 驗證
- `cargo test -p oh-my-moda-hooks --lib`：283 passed（本地）
- `cargo test -p oh-my-moda-config --lib`：1363 passed（本地）
- `quick_test.py test oh-my-moda-cli sa150_`：QUICK PASS，2 項（GitHub runner #53212202738）
- `quick_test.py test oh-my-moda-hooks --lib`：QUICK PASS，283 項（GitHub runner #53212536969）
- `quick_test.py test oh-my-moda-config --lib`：QUICK PASS，1363 項（GitHub runner #53212780552）
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK

PR 待 lead／pm 審核，不自行合併。
