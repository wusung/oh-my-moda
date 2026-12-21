**Task ID:** SA-252
**PR:** #563 https://github.com/wusung/oh-my-moda/pull/563
**分支：** SA-252-swe-20262131
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20262131
**Head：** 9e2218bbe12a35888c2a6c41ad88aae2032e323c
**標題：** Redo：接入 code_conventions 系統提示片段，修復 AC-242-01／02
**開立：** task_pr.py 2026-12-21 09:24:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-252（Redo：驗收失敗退回）
**分支：** SA-252-swe-20262131
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20262131
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-252-swe-20262131.md
**提交：** `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-252-swe-20262131 log --oneline main..HEAD`
9e2218bbe SA-252: Redo 接入 code_conventions 系統提示片段（REQ-242）

**逐條對應退回原因的修正（驗收檔 docs/acceptance/SA-252.md）：**
- AC-242-01 ❌「system prompt 未帶入偵測縮排：P2 2 空格行『<無>』」：新增 crates/oh-my-moda-agent/src/code_conventions/prompt.rs，對 cwd 採樣 git 管理原始碼檔（前 20 個，5 秒上限，NFR-242-01），偵測後產生含「2 spaces」的系統提示片段；agent.rs system_prompt_parts 新增一行 push（--bare 時略過），stub 記錄的 system prompt 現在會帶入偵測結果。
- AC-242-02 ❌「system prompt 未帶入偵測命名：P2 snake_case 行『<無>』」：同片段帶入「naming = snake_case」；偵測不明確時為「unclear」且不臆測，P4 4 空格／camelCase 對照組不會誤植 2 空格／snake_case。
- AC-242-03 ✅ 維持：prompt.rs 僅產生建議指示（不自動格式化，格式化交由 hook 或使用者專門指令），不修改任何既有檔案。

**驗收條件：** AC-242-01／02 以 stub 記錄的 system prompt 含偵測結果為準（P2 與 P4 對照組排除泛用文字）；AC-242-03 不自動修改既有檔案格式。分類：實作缺陷（code_conventions 模組未接入 system prompt），不屬其他任務，無阻塞條件，全部實作。

**本機驗證：** `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全過（3 個 auth 測試失敗為環境變數 OMMD_AUTH_TOKEN/OMMD_API_KEY 預期差異，與本改動無關且預先存在）。

**筆記：** docs/notes/swe/SA-252.md 與修正同一個 commit（結果／根因／教訓）。
