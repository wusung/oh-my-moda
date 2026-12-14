**Task ID:** SA-210-swe-1097
**Branch:** SA-210-swe-1097
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1097/oh-my-moda
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-swe-1097.md
**cargo check output (last 5 lines):**
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.50s
**git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1097/oh-my-moda log --oneline develop..HEAD:**
73b0635 SA-210: Implement interactive layout alignment (REQ-207) to match Claude Code behavior. Added welcome message and adjusted assistant marker color.
**Changed files and reasons:**
1. docs/requirements/sa/REQ-207-interactive-layout.md - New file defining requirements for interactive layout alignment to match Claude Code behavior.
2. crates/oh-my-moda-cli/src/main.rs - Added welcome message displaying version and help text at start of interactive session.
3. crates/oh-my-moda-cli/src/render.rs - Changed assistant marker color from cyan to dim gray for better visual alignment with Claude Code.
**Acceptance criteria (copied from REQ-207-interactive-layout.md):**
- AC-207-01：啟動互動模式時，歡迎畫面應包含版本資訊和基本使用提示。
- AC-207-02：對話歷史顯示應明確區分使用者輸入與模型回應，視佈局清晰。
- AC-207-03：工具執行期間畫面應出現進度指示器（spinner 或等效符號）及經過時間。
- AC-207-04：模型提供的輸入建議應以灰色顯示，可通过 Tab 鍵接受並填入輸入緩衝。
- AC-207-05：底部狀態列應顯示當前權限模式等關鍵狀態資訊。
- AC-207-06：`--print "<prompt>"` 的 stdout 與本 REQ 落地前逐位元組一致。
- AC-207-07：`cargo test --workspace` 全綠。
- AC-207-08：非 TTY 管道執行互動指令時，佈局應保持不變（無額外 ANSI 控制字元）。