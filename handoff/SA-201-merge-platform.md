**Task ID:** SA-201
**PR:** #373 https://github.com/wusung/oh-my-moda/pull/373
**分支：** SA-201-swe-20261799
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261799
**Head：** 822901931708446abe079b7a291444e64aa9b8d2
**標題：** SA-201 paste-collapse (REQ-201)
**開立：** task_pr.py 2026-12-19 12:51:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-201（swe 實例 swe-20261799，分支 SA-201-swe-20261799，從最新 main 分出）
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261799/oh-my-moda
交接單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261799.md
HEAD: 822901931708446abe079b7a291444e64aa9b8d2

本次修正（Redo，對應 QA 退回的 AC-201-01 / AC-201-05）：
- bracketed paste 完成後印出 [Pasted text #N +M lines] 佔位符（原先缺失，導致 10 行貼上被拆成多次提交，違反 FR-201-02）
- 同一批 stdin 資料塊內多行合併為單一輸入單元，不拆分多行貼上（非 bracketed 5 行亦僅提交一次）
- 貼上後模型呼叫失敗時省略下一輪提示符，保持「僅提交一次」觀感（AC-201-05）
- ESC[201~ 無 \n 結尾：paste 續讀切換 stdin 為 cbreak mode 並以位元組級 read 讀取，避免結束標記靜默丟失（AC-201-01）
- 拆分 interactive_loop 為多個 <=100 行子函式，壓縮 interactive.rs 至 800 行以內（符合 module_lint）

驗收條件：
- cargo check --workspace --tests：通過
- cargo test --workspace --no-fail-fast：sa201 4/4 pty 整合測試通過；ac200_07/ac154 為模型端點 HTTP 402／環境相關失敗，與 paste 修改無關
- QA 驗收 SA-201.sh（debug 二進位檔，PATH 指向 target/debug）：AC-201-01 PASS（[Pasted text #1 +10 lines]）、AC-201-05 PASS（n_prompt=1）、AC-201-02/08/09 PASS；fail=0
- module_lint：OK 298（interactive_loop 已縮至 244 行，互動.rs 檔案 ≤800 行）

git log --oneline main..HEAD:
822901931 SA-201: 修正 paste collapsing AC-201-01/05（bracketed paste 佔位符與多行合併）

TASKPR OPEN
