**Task ID:** SA-210
**PR:** #590 https://github.com/wusung/oh-my-moda/pull/590
**分支：** SA-210-swe-20262165
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165
**Head：** 2818ccb6415b2b08f3a90e2eb4b26a5633f7f3db
**標題：** SA-210: 統一底部輸入列提示符為 "❯ "，符合 REQ-207 2026-12-22 修訂版
**開立：** task_pr.py 2026-12-22 15:44:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-210
Branch: SA-210-swe-20262165
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262165

## 本次修正

將 render.rs 與所有提示符欄位（FR-207-03／09、AC-207-03／09、AC-207-11、FR-207-14／AC-207-14）統一為「❯ 」，使 SA-210 實作符合 REQ-207 2026-12-22 修訂版（commit 0511075d9）。檢查 SA-210.sh 與 session_name.rs 測試，不將提示符放寬為「> 」與「❯ 」二者皆可，須僅採「❯ 」。

## 原因

PR #590 review agent FAIL（head 9be65f2eb）：REQ-207 對底部輸入列提示符自相矛盾（FR-207-03／AC-207-09 `> ` 與 FR-207-14／AC-207-14 `❯ `），render.rs 硬編碼 `"> "`，SA-210.sh 與 session_name.rs 放寬為二者皆可，不符 2026-12-22 PM 釐清與 REQ-207 修訂版。

## 範圍（僅本任務）

只修提示符相關檔；未混入與 SA-210 無關的檔案（如 D-102 分派單）。

## git log --oneline main..HEAD

2818ccb64 SA-210: 統一底部輸入列提示符為 "❯ "，符合 REQ-2027 2026-12-22 修訂版
9be65f2eb SA-210: 恢復 repl_bottom_prompt 的 statusline before_prompt 觸發，修復 sa096_statusline 四測試失敗
67af953e2 SA-210: 併入 main 解決 PR #590 衝結，保持模組化 lint 與 REQ-207 提示符修正
7e592d8a5 SA-210: 修正 PR #590 CI lint 失敗（interactive_loop 拆底部 bar 輔助函式，239 行→229 行＜baseline 235；render.rs input_prompt 改為固定 ">"，符合 2026-12-16 REQ-207 FR-207-03/09/10 釐清，REQ-207 文件不改）
541bb3e6c SA-210: 實作固定底部輸入區（render/interactive/goal_command），嚴格 AC-207-14 pty 驗收，sa210_pty.py 進 repo

## 驗收條件

- cargo check --workspace --tests：通過（exit 0）
- cargo test --workspace --no-fail-fast：全綠（exit 0；sa096_statusline、session_name 等皆通過）
- module_lint：無新違規（測試檔寬度 ≤ 上限；未增函式）
- PR 說明僅含本任務檔，未混入 D-102 等無關檔

PR 保持開著，重推後同一張 PR 更新、重新 review。本輪不合併、不移除 worktree、不直接執行 gh。
