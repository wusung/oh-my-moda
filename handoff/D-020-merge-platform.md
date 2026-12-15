**Task ID:** D-020
**PR:** #156 https://github.com/wusung/oh-my-moda/pull/156
**分支：** D-020-swe-20261387
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261387
**Head：** 18d43fe9654fbcc7b3b2679ef7b5e9ebe164df46
**標題：** 互動模式非法 UTF-8 輸入不終止 session
**開立：** task_pr.py 2026-12-15 10:07:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-020
**分支:** D-020-swe-20261387
**worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261387
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261387/handoff/D-020-swe-20261393.md（檔案不存在，該任務尚未開立過交接單，先以此 PR 開立 task）
**git log --oneline main..HEAD:**
18d43fe9 D-020: 合入 main 解決 PR 與 main 衝突
94bd91f1 D-020: 互動模式非法 UTF-8 輸入不終止 session
**改了哪些檔與原因:**
- oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs：互動模式遇到非法 UTF-8 輸入時不終止 session，改為錯誤提示並繼續（D-020 核心修正）
- oh-my-moda/crates/oh-my-moda-cli/src/lib.rs：新增 line_input 模組宣告（1 行）
- oh-my-moda/crates/oh-my-moda-cli/src/line_input.rs：新增非法 UTF-8 輸入的安全讀取與處理邏輯（116 行，新檔）
- oh-my-moda/crates/oh-my-moda-cli/src/line_input/tests.rs：line_input 單元測試（35 行，新檔）
- oh-my-moda/crates/oh-my-moda-cli/tests/d020_invalid_utf8.rs：非法 UTF-8 輸入整合測試（29 行，新檔）
- scripts/module-baseline.json：line_input.rs 新檔寫入 module baseline（2 行變更）
- 其餘為 `git merge main` 解決 PR 與 main 衝突所帶入的 main 分支變更
**驗收條件:**
- cargo check --workspace --tests 通過
- cargo test --workspace --no-fail-fast 全部通過
- 非法 UTF-8 輸入不導致 session 終止，以錯誤提示繼續
