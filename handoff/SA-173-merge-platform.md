**Task ID:** SA-173
**PR:** #109 https://github.com/wusung/oh-my-moda/pull/109
**分支：** SA-173-swe-20261303
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303
**Head：** c0f6ba4b3f4aff20edbde82e2a2770905c2efa91
**標題：** SA-173: disableBypassPermissionsMode/disableAutoMode managed 閘門
**開立：** task_pr.py 2026-12-14 03:36:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-173
**分支：** SA-173-swe-20261303
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303
**交接單：** handoff/SA-173-swe-20261306.md
**本次修正：** settings.rs 補 `permissions.disableBypassPermissionsMode` 與頂層／`permissions.disableAutoMode` 的 `#[serde(rename = "...")]`，camelCase 設定鍵不再被 serde 靜默忽略，閘門可從設定檔啟動；setup.rs `load_settings` 在 `--permission-prompts auto` 覆寫後重新套用 `permission_gate::apply_gate`，CLI 旗標不得繞過 bypass／auto 閘門（REQ-173 OQ-2：prompts:auto 納入閘門）。
**原因：** PR #109 review agent FAIL（SA-173-verify-fail.md，實作缺陷）。
**git log --oneline main..HEAD：**
c0f6ba4b SA-173: 修正閘門鍵 serde rename 與 CLI --permission-prompts auto 覆寫順序（REQ-173）
0d6da7be SA-173: 實作 disableBypassPermissionsMode/disableAutoMode managed 閘門（REQ-173）
**驗收條件：** AC-173-01～AC-173-13 全數通過（REQ-173 §驗收條件）：bypass 閘門基本＋stderr 含 permission-mode-gate；跨層 any-true-wins；auto 閘門＋別名；閘門獨立；歧義值 fail-closed；deny 不變；零新增請求；向後相容（cargo test --workspace 全數通過，啟動輸出無差異）；警告僅 stderr 且無機密；/permissions 可見性；mode 入口封鎖；fail-closed 疊加無 panic；prompts=auto 納入閘門。
