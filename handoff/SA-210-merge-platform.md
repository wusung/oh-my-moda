**Task ID:** SA-210
**PR:** #30 https://github.com/wusung/oh-my-moda/pull/30
**分支：** SA-210-swe-1167
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
**Head：** 40dbd96f4b959c98576da7c6c822ddf36d4268c7
**標題：** Interactive layout alignment
**開立：** task_pr.py 2026-12-10 08:05:47（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-210
**分支:** SA-210-swe-1167
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167
**本次修正與原因:**
1. 修正 display_welcome_screen 函式簽名：將函式從無參數版本變為接受 current_dir 和 model_name 參數，以符合 main.rs 中的呼叫方式
2. 新增 handle_vscode_insiders_mode 函式：實現 VS Code Insiders 內建編輯器模式的基本框架
3. 修正 prompt 函式：使其正確使用 name 參數，當提供 session name 時顯示為 "[session] > "，當未提供時顯示為 "> "，這修正了既有測試失敗的問題
**cargo check 最後 5 行:**
  |
help: consider removing the dependency on `crossterm`
warning: unused dependency `markdown`
 --> crates/oh-my-moda-ui/Cargo.toml:9:1
  |
9 | markdown = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
**git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-1167 log --oneline main..HEAD:**
a097f6a7 SA-210: Fix display_welcome_screen function signature, add handle_vscode_insiders_mode, and fix prompt function to use name parameter
40dbd96f Update files from merge
5e2eacf6 SA-210-swe-1167: Fix interactive prompt and welcome screen
**驗收條件:**
- 解決 PR #30 與 main 的衝突
- 修正审核代理失敗，確保 prompt 函式正確處理 session name
- welcome screen 正確顯示當前目錄和模型名稱
- 基本的 VS Code Insiders 模式功能可用
