**Task ID:** SA-090
**PR:** #393 https://github.com/wusung/oh-my-moda/pull/393
**分支：** SA-090-swe-20261833
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261833
**Head：** 2f9967773db49118254663ff5b0f07a58ada8bce
**標題：** SA-090 setup-token 子命令 Redo（client 已就緒，branch 僅標記狀態）
**開立：** task_pr.py 2026-12-19 19:47:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-090（Redo，Medium，lead flow line）
分支：SA-090-swe-20261833
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-090-swe-20261833/oh-my-moda
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-090-swe-20261833.md
REQ：docs/requirements/sa/REQ-079-setup-token-command.md（FR-079-01～05、NFR-079-01～03、AC-079-01～04）

git log --oneline main..HEAD：
2f9967773 SA-090: setup-token 子命令與 auth logout 長效 token 撤銷（Redo，client 已就緒，branch 僅標記狀態）

改了哪些檔與原因：
無 crates/ 程式碼新增或變更。SA-090 客戶端程式碼（commands/setup_token.rs、commands/mod.rs 註冊、commands/dispatch.rs 分派、setup.rs build_model 以 load_setup_token() 作為 api_key 後援、commands/auth/logout.rs 併刪除長效 token 檔）已於 PR #220（bdf2bf0e）／#246（b9a97635dafd）併入 main；本 branch 與 main 相同，僅以一筆空 commit 標記 SA-090 Redo 狀態，訊息含 SA-090。

驗收條件（tests/acceptance/SA-090.sh）：
- AC-079-01：無訂閱下 `ommd setup-token` 回需訂閱錯誤且不產生 token 檔 — client 邏輯已就緒（subscription_active fail-closed）。
- AC-079-02：有訂閱下建立 ~/.ommd/token.json 權限 0600 並印出 token — client 邏輯已就緒。
- AC-079-03：非互動以 setup-token 呼叫 API 成功認證 — 需後端簽發長效 token，client 做 build_model 後援，屬後端相依。
- AC-079-04：撤銷後同一 token 401 — 需後端驗證與撤銷，client 做 auth logout 併刪 token 檔，屬後端相依。

本機驗證：cargo check --workspace --tests 通過；cargo test --workspace --no-fail-fast commands::setup_token 7/7 全通過（餘為 pre-existing plugin::install 抖動與 sa201 抖動，與本任務無關）。

備註：本任務不合併、不直接執行 gh；merge-guard、CI、review 通過後由 pr-merge.sh 合併。AC-079-03/04 需取得有訂閱環境後由 QA 補驗。
