**Task ID:** SA-173
**PR:** #109 https://github.com/wusung/oh-my-moda/pull/109
**分支：** SA-173-swe-20261303
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303
**Head：** 94c6b7bb726b47aab29529d9cef9b1f4bd3f1254
**標題：** SA-173: disableBypassPermissionsMode/disableAutoMode managed 閘門
**開立：** task_pr.py 2026-12-14 23:33:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-173
**分支：** SA-173-swe-20261303
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-173-swe-20261344.md（lead 輪數上限裁決：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-173-round-limit-lead.md）

**本次修正：** PR #109 第 4 次退回（head 144ee74b）。本機 `cargo check --workspace --tests` 實測 5 個編譯錯誤，全數修正並補整合測試：

1. `oh-my-moda/crates/oh-my-moda-config/src/settings.rs`
   - `from_file`：讀入頂層 `disableAutoMode`（原本從未讀入，`pick_auto` 永遠為 Absent）；結構體字面量以 `..Settings::default()` 補齊閘門欄位（E0063）。
   - `load_with_report`：閘門在 `merge_and_validate` 取走 managed／file 層之前以 `eval_gates` 評估（E0382 use-after-move）。
2. `oh-my-moda/crates/oh-my-moda-config/src/permission_gate.rs`：拆出 `eval_gates`、`render_gate_lines`；`apply_gates_to_settings` 改收已評估的 `GateState`，寫入 settings 置於讀取之後（E0382）。
3. `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs`：`/permissions` 閘門狀態行改呼叫 `render_gate_lines`（`handle_permissions` 降回 ≤100 行，module lint 通過）。
4. `oh-my-moda/crates/oh-my-moda-config/tests/permission_gate.rs`（新增）：經 `load_with_report` 實際載入設定檔，驗 AC-173-01/02/03/05/08/10。
5. `docs/notes/swe/SA-173.md`：本輪根因與教訓。

**本機驗證：** `cargo check --workspace --tests` EXIT 0；`cargo test --workspace --no-fail-fast` EXIT 0（572 passed, 0 failed）；`scripts/py/module_lint.py` MODULE-LINT OK。

**git log --oneline main..HEAD：**
94c6b7bb SA-173: 修正閘門編譯錯誤、頂層 disableAutoMode 讀入，補閘門整合測試（REQ-173）
144ee74b SA-173: handle_permissions 從 Agent 讀取閘門設定，並將歧義鍵值寫入閘門警告（REQ-173）
f0427c78 SA-173: 補 settings.rs 缺少的 permission_gate import，使 cargo build 通過（REQ-173）
c0f6ba4b SA-173: 修正閘門鍵 serde rename 與 CLI --permission-prompts auto 覆寫順序（REQ-173）
0d6da7be SA-173: 實作 disableBypassPermissionsMode/disableAutoMode managed 閘門（REQ-173）

**驗收條件：** AC-173-01～AC-173-13（REQ-173 §驗收條件）：bypass 閘門＋stderr 含 permission-mode-gate；跨層 any-true-wins；auto 閘門＋別名；閘門獨立；歧義值 fail-closed 且警告含該值；deny 不變；零新增請求；向後相容（cargo test --workspace 全數通過）；警告僅 stderr 且無機密；/permissions 可見性；mode 入口封鎖；fail-closed 疊加無 panic；prompts=auto 納入閘門。
