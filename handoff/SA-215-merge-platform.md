**Task ID:** SA-215
**PR:** #139 https://github.com/wusung/oh-my-moda/pull/139
**分支：** SA-215-swe-20261351
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-215-swe-20261351
**Head：** de86deae112542c30acb6f9077bc86fd43010a83
**標題：** SA-215: 驗證 --agents/--agents-file 載入與 boot3_hooks a4 POSIX 修正
**開立：** task_pr.py 2026-12-15 03:27:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-215
分支: SA-215-swe-20261351
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-215-swe-20261351/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-215-swe-20261351.md

git log --oneline main..HEAD:
de86deae SA-215: 驗證 --agents/--agents-file 載入與 boot3_hooks a4 POSIX 修正（default.rs::run 318 行於基準內；a4 僅用 POSIX 語法；module_lint / cargo check / cargo test 全部通過，無額外檔案變更）

改了哪些檔與原因：
- 無額外檔案變更。SA-215 的兩項修正（default.rs::run 抽出 load_print_agent_types helper 使其回到模組化基準 318 行；boot3_hooks.rs a4 hook fixture 改為僅用 POSIX 語法，避免 /bin/sh=dash 的 here-string 語法錯誤）已為本分支 HEAD（c4d61cda，與 main 同）的祖先。本次僅於同一分支補上標記 SA-215 的 commit，以便重推 task PR（#116）。

驗收條件（依交接單 Step 3）：
- module_lint.py --repo <worktree> → exit 0（MODULE-LINT OK 126）
- cargo check --workspace --tests → EXIT=0（僅 warnings，無錯誤）
- cargo test --workspace --no-fail-fast → EXIT=0（全部測試通過）

本次不寫測試報告／QA、不合併、不移除 worktree（由 review tab 與 pr-merge.sh 處理）。
