**Task ID:** SA-173
**PR:** #109 https://github.com/wusung/oh-my-moda/pull/109
**分支：** SA-173-swe-20261303
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303
**Head：** f0427c7846e41003c119b4fdcc783c3d0229d544
**標題：** SA-173: disableBypassPermissionsMode/disableAutoMode managed 閘門
**開立：** task_pr.py 2026-12-14 04:30:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-173
**分支：** SA-173-swe-20261303
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303
**交接單：** handoff/SA-173-swe-20261309.md

**本次修正：** oh-my-moda/crates/oh-my-moda-config/src/settings.rs 補 `use crate::permission_gate;`。0d6da7be／c0f6ba4b 新增 `permissions.disableBypassPermissionsMode`、`disableAutoMode`（頂層）與 `permissions.disableAutoMode` 的 `#[serde(rename = "...")]`，並在 `load_with_report`／`setup.rs::load_settings` 評估閘門（REQ-173），卻未 import permission_gate 模組；cargo build 編譯失敗（CI run 49154253974），PR #109 未合併。本次僅補 import 行，不改行程；serde 重命名與 CLI `--permission-prompts auto` 覆寫後重新套用閘門順序已由 c0f6ba4b 補齊。

**原因：** PR #109 CI FAIL（cargo build 編譯失敗，實作缺陷；SA-173-verify-fail.md）。

**git log --oneline main..HEAD：**
f0427c78 SA-173: 補 settings.rs 缺少的 permission_gate import，使 cargo build 通過（REQ-173）
c0f6ba4b SA-173: 修正閘門鍵 serde rename 與 CLI --permission-prompts auto 覆寫順序（REQ-173）
0d6da7be SA-173: 實作 disableBypassPermissionsMode/disableAutoMode managed 閘門（REQ-173）

**驗收條件：** AC-173-01～AC-173-13 全數通過（REQ-173 §驗收條件）：bypass 閘門基本＋stderr 含 permission-mode-gate；跨層 any-true-wins；auto 閘門＋別名；閘門獨立；歧義值 fail-closed；deny 不變；零新增請求；向後相容（cargo test --workspace 全數通過，啟動輸出無差異）；警告僅 stderr 且無機密；/permissions 可見性；mode 入口封鎖；fail-closed 疊加無 panic；prompts=auto 納入閘門。
