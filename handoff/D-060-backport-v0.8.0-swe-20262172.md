**Task ID:** D-060-backport-v0.8.0
**From:** lead (wD:pT)
**To:** swe-20262172 (wD:p2MR, tab wD:t2JS)
**Assignee:** swe-20262172
**Background:** 出版 v0.8.0-rc.16 失敗：D-060（PR #514，merge commit 904d240601a1518ab29e0932e8f3d8503bcf537d）cherry-pick 到 release/v0.8.0（基底 v0.8.0-rc.15 ce675cd8a）衝突，卡出版 v0.8.0 這條線（backlog Pending，Highest／擋部署）。sa043_permission_prompts ×7、sa074_run_loop ×1 失敗；根因：D-060 Redo 將 `resolve_max_tokens` 由同步改為 async，發訊息前先對 `GET /v1/models` 抓模型上限；sa043 自有 mock 不處理該請求，佔用 mock 連線槽位 #0 並儲存空 body，使 `bodies.get(1)` 變成初始訊息 JSON，7 項 sa043 斷言失敗。v0.8.0 是目前第一優先出版線（使用者指示「所有的資料都先處理 0.8.0」）。
**Scope:** 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda`（基底 v0.8.0-rc.15，分支 `D-060-backport-v0.8.0`，由 backport-register.sh 建立並登記）上做 `git cherry-pick 904d240601a1518ab29e0932e8f3d8503bcf537d` 並解決衝突、commit，只讓 release/v0.8.0 恢復。不改 `.github/`、`scripts/`、不整檔格式化、不寫合併單、不合併 main。修正後由 lead 執行 `backport-register.sh --seal D-060-backport-v0.8.0`，再 release.sh 下一輪合併本線。
**Acceptance Criteria:**
- `git cherry-pick 904d240601a1518ab29e0932e8f3d8503bcf537d` 成功（衝突全解決、commit 存在，commit 訊息含 D-060）。
- 在 worktree 的 oh-my-moda/ 內 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（0 失敗）。
- 回報 commit hash 與測試結果給 triage。
**Artifact Location:** 工作樹 /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0（oh-my-moda/ 內）；交接單 /home/ubuntu/Workspace/oh-my-moda/handoff/D-060-backport-v0.8.0-swe-20262172.md。
**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda status --short` 確認 worktree 乾淨且於分支 `D-060-backport-v0.8.0`（證據：無輸出、分支名）。
2. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda && git cherry-pick 904d240601a1518ab29e0932e8f3d8503bcf537d`，貼真實輸出（預期衝突；若因是合併 commit 需 `-m 1`，自行判斷並貼輸出）。
3. 逐檔解決衝突（從 cherry-pick 輸出與 `git status` 取得實際清單；已知候選：sa013_tool_allowlist.rs、sa039_forward_subagent_text.rs、sa060_ultrareview.rs、sa118_interrupt.rs、sa133_unchecked_action.rs 被 HEAD 刪除但 904d240 有修改；sa202.rs、session.rs、anthropic.rs 內容衝突；sa221_auth_request_path.rs 被 HEAD 刪除但 904d240 有修改）。每檔決定保留 D-060 修改（讓 d060_max_tokens 模型清單上限邏輯生效）或保持 HEAD 刪除，以最小範圍讓 cherry-pick 通過。
4. Bash：`git add <衝突檔案…> && git cherry-pick --continue`（或 `git cherry-pick -m 1 ...` 若需），貼真實輸出；確認 `git log -1 --format=%h %s` 為 cherry-pick 後新 commit。
5. Bash：`cd /home/ubuntu/Workspace/oh-my-moda-wt/D-060-backport-v0.8.0/oh-my-moda && cargo check --workspace --tests 2>&1 | tail -5` 與 `cargo test --workspace --no-fail-fast 2>&1 | tail -10`，貼真實輸出，確認 0 失敗。
6. 回覆 triage / lead：commit hash + 測試結果；完成後 lead 執行 `backport-register.sh --seal D-060-backport-v0.8.0`。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不要 prompt 自己；Edit 前必先 Read，old_string 從 Read 輸出逐字複製；Steps 依 handoff.md §4.1 A.2 每步寫「tool＋絕對路徑＋動作＋證據」；commit 訊息必含 D-060；只在該 worktree 操作，不碰 release/* 分支、不合併 main；不直接執行 gh。swe 不寫測試報告／QA、不合併、不移除 worktree（推進器處理）。
