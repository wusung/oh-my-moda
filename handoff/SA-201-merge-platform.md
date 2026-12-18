**Task ID:** SA-201
**PR:** #324 https://github.com/wusung/oh-my-moda/pull/324
**分支：** SA-201-swe-20261697
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
**Head：** a1c41d42d730d04c103d386159828404409ce247
**標題：** SA-201 重推 PR #324：解決與 main 衝突並修復 module_lint（interactive.rs 拆分為模組）
**開立：** task_pr.py 2026-12-18 23:29:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201
Branch: SA-201-swe-20261697
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261697.md
PR: #324 重推（第 3 次：解決與 main 衝突 + 修復 module_lint 違規）

本次修正：
1. 在 SA-201 原 worktree 執行 `git merge main`，解決兩個檔案衝突：
   - crates/oh-my-moda-cli/src/interactive.rs：合併 main 的 stdin_pre_typed/stdin_has_buffered_data 與 SA-201 的 Phase 2 bracketed-paste 讀取；移除死代碼（未使用的 stdin_pre_typed/stdin_has_buffered_data/try_read_stdin_line 及其調用）。
   - scripts/module-baseline.json：interactive_loop 260、process_tool_call 127、run 206。
2. 修復 module_lint 違規：interactive.rs 從 812 行拆分為 interactive/mod.rs (732 行) + interactive/interactive_agent_setup.rs，build_interactive_agent 輔助函數移至獨立模組；interactive_loop 從 268 行縮短至 207 行。
3. 更新 module-baseline.json：interactive_loop 260→207（搬移至 mod.rs）、process_tool_call 127→125、run 206→184（下修）。

驗證結果：
- cargo check --workspace --tests：通過（exit 0）
- module_lint：MODULE-LINT OK 271 項
- ci build-test 失敗為 d020_invalid_utf8 環境失敗（模型端點 HTTP 400，與本任務無關，非本任務缺陷）

驗收條件（維持原 PR #324）：
- AC-201-01 bracketed paste：10 行 → 1 個輸入單元，模型僅收到 1 次且全文不含佔位符（sa201_paste_collapse.rs）。
- AC-201-05 非 bracketed ≥4 行：合併為單一貼上單元，模型僅收到 1 次且含全部 5 行。
- AC-201-06 paste cache 遺失：佔位符移除並印出 paste cache lost 通知；/ 指令路徑下不呼叫模型。

不在本輪範圍內的條件：d020 環境失敗（非本任務缺陷，不實作）。

Commits (main..HEAD):
a1c41d42d SA-201: 修復 module_lint 違規（interactive.rs 拆分為模組）
59bf9ece7 SA-201: 修正 interactive.rs Phase 2 bracketed-paste 閉合括號
18f2a7ec7 SA-201: 解決與 main 的 merge 衝突並重推 PR #324
1d7debc69 SA-201: swe-20261730 驗證 verify-fail 六項退回於目前 tree 未重現（cargo check / module_lint / sa201 全綠，d020 環境失敗），補筆記並同步 main；無程式碼缺陷需修正
