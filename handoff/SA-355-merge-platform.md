**Task ID:** SA-355
**PR:** #953 https://github.com/wusung/oh-my-moda/pull/953
**分支：** SA-355-swe-20262580
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580
**Head：** 88e853686e0b1f43a6cb167001b721fc24ab3172
**標題：** SA-355: 核准選單的「不再詢問」與切換 accept edits（B2a）
**開立：** task_pr.py 2026-12-29 09:44:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-355（B2a，PR 檢查修正）
**分支：** SA-355-swe-20262580
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-swe-20262589.md（退回檔：handoff/SA-355-verify-fail.md）

## 本次修正
1. 與 main 衝突：`oh-my-moda-cli/tests/it/main.rs` 保留 `mod sa355_session_rules;` 與 `mod sa359_mcp_health;` 兩行（依字母序）。合併 commit `db20b4473`。
2. `d280_command_guard`：`local_rules/ignore.rs` 的 git 子行程改用 `sensitive_command`；家目錄改採 `pick_home`（設定檔 HOME 優先，與 `sensitive_command` 交給 git 的 HOME 一致）；單元測試 `local_rules/ignore/tests.rs`。
3. `d174_safe_mode_policy`：`settings/local_main.rs::is_main_local` 排除 cwd 自己的 local 檔，頂層 `allowedTools` 不再被 `reduce` 丟掉；單元測試 `settings/local_main/tests.rs`（repo 根目錄、linked worktree、子目錄、頂層 allowedTools 計入）。

## 未做的退回項目
無。退回檔所列三項（衝突、d280、d174）皆已處理。

## 驗證（GitHub，本 head 88e853686）
- `oh-my-moda-config d280_`：2 passed — 52426561510
- `oh-my-moda-config --lib local_`：21 passed — 52426737753
- `oh-my-moda-cli d174_`：24 passed — 52426947555
- `oh-my-moda-cli sa355_`：22 passed — 52427176518
- module_lint：OK（本機）

## 提交
`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580 log --oneline main..HEAD`
