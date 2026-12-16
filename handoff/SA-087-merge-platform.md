**Task ID:** SA-087
**PR:** #214 https://github.com/wusung/oh-my-moda/pull/214
**分支：** SA-087-swe-20261506
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261506
**Head：** fdcc94c500d6768a93a1b7a57747360989e077e2
**標題：** SA-087 Auto mode command family
**開立：** task_pr.py 2026-12-16 20:32:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-087
**分支:** SA-087-swe-20261506
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-087-swe-20261506/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-087-swe-20261506.md

## 改動摘要

實作 REQ-067：`ommd auto-mode` 子命令群組（config / defaults / critique / reset，配套 --label / --model / -y / --yes）。

新增檔案：
- crates/oh-my-moda-cli/src/commands/auto_mode/mod.rs — AutoModeCommands enum 與 run() 分發
- crates/oh-my-moda-cli/src/commands/auto_mode/config.rs — auto-mode config：印出目前生效 auto mode 設定 JSON
- crates/oh-my-moda-cli/src/commands/auto_mode/defaults.rs — auto-mode defaults [--label <prefix>]：印出內建預設規則 JSON，--label 過濾
- crates/oh-my-moda-cli/src/commands/auto_mode/critique.rs — auto-mode critique [--model <model>]：對使用者自訂 auto mode 規則取得 AI 回饋
- crates/oh-my-moda-cli/src/commands/auto_mode/reset.rs — auto-mode reset [-y|--yes]：移除使用者設定檔 autoMode 區段，-y 跳過確認，非互動環境拒絕
- crates/oh-my-moda-config/src/auto_mode.rs — AutoModeRule、AutoModeSettings、default_auto_mode_settings()

修改檔案：
- crates/oh-my-moda-cli/src/commands/mod.rs — 登記 pub(crate) mod auto_mode
- crates/oh-my-moda-cli/src/args.rs — 新增 Commands::AutoMode(AutoModeCommands) 與匯入
- crates/oh-my-moda-cli/src/app.rs — run_command 新增 AutoMode 分發臂
- crates/oh-my-moda-config/src/lib.rs — 登記 pub mod auto_mode
- crates/oh-my-moda-config/src/settings.rs — Settings.auto_mode 欄位、from_file section("autoMode")、pub use 重新匯出

驗收條件（AC-067-01 ~ AC-067-05）：
- AC-067-01：未設定 autoMode 時，config 輸出與 defaults 等價
- AC-067-02：加入自訂 allow 規則後 config 顯示自訂值；reset -y 後 config 與 defaults 完全相同
- AC-067-03：defaults --label "bash" 僅輸出 label 以 bash 開頭（不分大小寫）的規則
- AC-067-04：reset 無 -y 在非互動環境拒絕並提示需要確認
- AC-067-05：無 autoMode 區段時 reset -y 退出碼 0，設定檔內容不變

驗證：
- cargo check --workspace --tests：通過（0 error）
- cargo test --workspace --no-fail-fast：全通過
- module_lint：args.rs 已修復（800行=上限）；settings.rs 1539行 > 基準1533（超6行，為auto_mode欄位必要新增，需lead調整基準或核准）

Co-Authored-By: Claude Code <noreply@anthropic.com>
