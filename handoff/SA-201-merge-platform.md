**Task ID:** SA-201
**PR:** #111 https://github.com/wusung/oh-my-moda/pull/111
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Head：** 3c8a54ed654edd93c2621cdde2a8b9e6e18d8539
**標題：** SA-201: 修正貼上輸入被拆分為多次提交（補 pty 整合測試、重推 PR #97）
**開立：** task_pr.py 2026-12-14 03:42:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-201
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261305.md
**git log --oneline main..HEAD:**
3c8a54ed SA-201: 補 pty 整合測試並重推 PR #97（AC-201-10）
5fc57537 Merge branch 'main' into SA-201-swe-20261286
e8214941 SA-201: 修正 paste 模組編譯錯誤與模組化 lint 違規
727b695a SA-201: 修正貼上輸入被拆分為多次提交
84f4e5de Merge branch 'main' into SA-201-swe-20261286
936a5a06 SA-201: 合併 main 解 PR #97 衝突（--paste-cache-dir 與 main 端 --max-turns 並存），重推同一張 PR
1cda0506 SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊＋paste cache＋零寬字元移除）

**改了哪些檔與原因：**
- 新增 crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs：AC-201-10 pty 整合測試，覆蓋 AC-201-01（bracketed paste 10 行→佔位符＋完整內容送出）、AC-201-05（非 bracketed paste 5 行→僅提交一次、內含全部 5 行）、AC-201-06（paste-cache 遺失時移除佔位符並通知；/ 命令情境取消提交）。由 cargo test --workspace（GitHub Actions CI）判定全綠。

**驗收條件：**
- 新增 crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs，覆蓋 AC-201-01/05/06。
- commit 訊息含 Task ID SA-201。
- 以 task_pr.py open SA-201 重推（更新 PR #97），PR 紀錄寫 handoff/SA-201-merge-platform.md。

**純文件：** 否
