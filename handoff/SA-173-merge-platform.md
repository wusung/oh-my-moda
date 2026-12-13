**Task ID:** SA-173
**PR:** #109 https://github.com/wusung/oh-my-moda/pull/109
**分支：** SA-173-swe-20261303
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303
**Head：** 144ee74b7db3d29842ccf1c4aeab96b8b307212c
**標題：** SA-173: disableBypassPermissionsMode/disableAutoMode managed 閘門
**開立：** task_pr.py 2026-12-14 05:41:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-173
**分支：** SA-173-swe-20261303
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303
**交接單：** handoff/SA-173-swe-20261309.md

**本次修正：** 修正 PR #109 review agent FAIL（SA-173-verify-fail.md，head f0427c78，實作缺陷），在原分支 SA-173-swe-20261303 修正後重推同一張 PR（#109）重新 review。

1. `oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs`：`handle_permissions`（`impl SkillManager`）引用不存在的 `self.settings.disable_bypass_gate`/`disable_auto_gate`，導致 `cargo build` 在 crates/ 失敗。改為從 `Agent` 讀取設定（`agent.settings`，`Arc<Settings>`）；`handle_permissions` 新增 `agent: &mut Agent` 參數，呼叫處 `handle_slash_command` 已傳入 `agent`（與 `/permission-mode` 等既有處理器一致）。
2. `oh-my-moda/crates/oh-my-moda-config/src/permission_gate.rs`：`GateValue::Ambiguous` 保留原始值的 JSON 表示；`eval_gate` 的歧義值警告現輸出「閘門鍵值 <值> 非 \"disable\" 亦非 false，視為啟用（fail-closed）：<路徑>」，滿足 AC-173-05「警告須含該值」。

**原因：** PR #109 review agent FAIL（合入 main 前擋下，PR 未合併），依 verify-fail 建議在原分支修正並重推。

**git log --oneline main..HEAD：**
144ee74b SA-173: handle_permissions 從 Agent 讀取閘門設定，並將歧義鍵值寫入閘門警告（REQ-173）
f0427c78 SA-173: 補 settings.rs 缺少的 permission_gate import，使 cargo build 通過（REQ-173）
c0f6ba4b SA-173: 修正閘門鍵 serde rename 與 CLI --permission-prompts auto 覆寫順序（REQ-173）
0d6da7be SA-173: 實作 disableBypassPermissionsMode/disableAutoMode managed 閘門（REQ-173）

**驗收條件：** AC-173-01～AC-173-13 全數通過（REQ-173 §驗收條件）：bypass 閘門基本＋stderr 含 permission-mode-gate；跨層 any-true-wins；auto 閘門＋別名；閘門獨立；歧義值 fail-closed；deny 不變；零新增請求；向後相容（cargo test --workspace 全數通過，啟動輸出無差異）；警告僅 stderr 且無機密；/permissions 可見性；mode 入口封鎖；fail-closed 疊加無 panic；prompts=auto 納入閘門。
