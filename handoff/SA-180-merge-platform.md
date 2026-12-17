**Task ID:** SA-180
**PR:** #300 https://github.com/wusung/oh-my-moda/pull/300
**分支：** SA-180-swe-20261669
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261669
**Head：** eb5de8696e38fa255762c660345a6d45a47ac84b
**標題：** Redo 實作 REQ-128 permissions.n，等待提示路徑降為直接拒絕
**開立：** task_pr.py 2026-12-18 04:30:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-180
**分支:** SA-180-swe-20261669
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261669
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261669.md
**git log --oneline main..HEAD:**
eb5de8696 SA-180: Redo 實作 REQ-128 permissions.n，等待提示路徑降為直接拒絕

**逐條對應退回原因的修正:**
之前 SA-180 系列實作的是 REQ-180（auto mode 權限分類器不限 Claude 模型），與本 handoff 指派的 REQ-128（permissions.n）不符。本輪依 handoff 明確指派，實作 REQ-128：`permissions.n: true` 時，任何「將等待權限提示」的工具呼叫直接拒絕、不執行、回合繼續；適用於頂層終端機、subagent、teammate 三路徑（共用 `loop_.rs::permission_gate`）。拒絕訊息含工具名稱與 `permissions.n` 當稽核記錄；deny 規則優先於 n（FR-128-05/06，不動 `decide()` 矩陣）；非布林 n 在設定載入階段明確報錯 `fail_closed=true`（AC-128-05）；未設定時行為與現行版本完全一致。

**改了哪些檔與原因:**
- crates/oh-my-moda-config/src/settings.rs：PermissionsSettings 新增 `n` boolean 欄位（serde rename "n"，default false）；net 0 行（同檔刪 3 行空白抵銷）
- crates/oh-my-moda-agent/src/loop_.rs：permission_gate() 的 `Decision::Prompt` 分支加 `permissions.n` 判斷，true 時回 `ToolPermission::Deny(format!("permission denied by settings: {shown}（permissions.n：{reason}）"))`，否則維持 `NeedsPrompt(reason)`；net 0 行（刪 1 行空白＋新增 mod 行抵銷）；新增 `#[cfg(test)] mod permission_n_tests;`
- crates/oh-my-moda-agent/src/loop_/permission_n_tests.rs：新檔，自備 MockModel，僅測 `permission_gate` 的 `n` 分支（n=true 時 write 直接 Deny 且訊息含工具名稱與 n；n=false 時維持 NeedsPrompt；命中 deny 規則時不標示 n，deny 優先序不變）
- crates/oh-my-moda-config/tests/permission_gate.rs：補 3 個設定載入測試（permissions_n_true_is_parsed、permissions_n_absent_defaults_false、permissions_n_invalid_type_fail_closed；AC-128-05 非布林 n 導致 fail_closed=true）
- oh-my-moda/docs/notes/swe/SA-180.md：追加 `## 2026-12-18 swe-20261669 Redo` 筆記（結果、根因、教訓）

**驗收條件:**
- permissions.n: true 時，任何「將等待提示」的工具呼叫直接拒絕、不執行、回合繼續（頂層終端機、subagent、teammate 三路徑）
- 拒絕訊息含工具名稱與 `permissions.n` 當稽核記錄（FR-128-04）
- deny 規則優先於 n，不動 `decide()` 矩陣（FR-128-05/06）
- 非布林 n 在設定載入階段明確報錯 `fail_closed=true`（AC-128-05）
- 未設定 `permissions.n` 時行為與現行版本完全一致（default false）
- `cargo check --workspace --tests` EXIT=0
- `cargo test --workspace --no-fail-fast` 全區 0 失敗
- `module_lint` MODULE-LINT OK 238（所有編輯按檔淨行數為 0，未新增違規、未上調基準）

**差異註記:** backlog SA-180 列實際描述的是 REQ-180（auto mode 權限分類器），而本 handoff 指派的是 REQ-128（permissions.n）。已依 handoff 明確指派實作 REQ-128；建議續作向 lead/PM 確認此差異，避免實作錯誤需求。
