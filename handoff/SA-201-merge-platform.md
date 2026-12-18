**Task ID:** SA-201
**PR:** #324 https://github.com/wusung/oh-my-moda/pull/324
**分支：** SA-201-swe-20261697
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
**Head：** 59bf9ece7d56b8974b857c191f333313a20ca581
**標題：** SA-201 重推 PR #324：解決與 main 的 merge 衝突（interactive.rs、module-baseline.json）
**開立：** task_pr.py 2026-12-18 22:49:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201
Branch: SA-201-swe-20261697
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261697
Handoff: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261697.md
PR: #324 重推（解決與 main 的 merge 衝突）

本次修正：
- 在 SA-201 原 worktree 執行 `git merge main`，解決兩個檔案的內容衝突：
  - crates/oh-my-moda-cli/src/interactive.rs：合併 main 的 `stdin_pre_typed` / `stdin_has_buffered_data` 與 SA-201 的 Phase 2 bracketed-paste 位元組讀取；`interactive_loop` 維持 260 行；無重複定義，無衝突標記；修正 Phase 2 bracketed-paste 結束標記讀取後的終端設定還原與函數閉合。
  - scripts/module-baseline.json：`interactive_loop` 260（SA-201 縮短），`process_tool_call` 127、`run` 206（取 main 值，SA-201 未改動此兩函數）。
- 新增 2 個 commit（merge 衝突解決 + Phase 2 閉合括號修正）。

驗收條件（維持原 PR #324）：
- AC-201-01 bracketed paste：10 行 → 1 個輸入單元，模型僅收到 1 次且全文不含佔位符（sa201_paste_collapse.rs）。
- AC-201-05 非 bracketed ≥4 行：合併為單一貼上單元，模型僅收到 1 次且含全部 5 行。
- AC-201-06 paste cache 遺失：佔位符移除並印出 paste cache lost 通知；/ 指令路徑下不呼叫模型。
- cargo check / cargo test：CI 仍為最終判定。

不在本輪範圍內的條件：d020 環境失敗（非本任務缺陷，不實作）。

Commits (main..HEAD):
59bf9ece7 SA-201: 修正 interactive.rs Phase 2 bracketed-paste 閉合括號
18f2a7ec7 SA-201: 解決與 main 的 merge 衝突並重推 PR #324
1d7debc69 SA-201: swe-20261730 驗證 verify-fail 六項退回於目前 tree 未重現（cargo check / module_lint / sa201 全綠，d020 環境失敗），補筆記並同步 main；無程式碼缺陷需修正
70e35f5c4 Merge branch 'main' into SA-201-swe-20261697
