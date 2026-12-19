**Task ID:** D-009
**PR:** #408 https://github.com/wusung/oh-my-moda/pull/408
**分支：** D-009-swe-20261865
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-009-swe-20261865
**Head：** 1781df311b140a2226246250615878331a81e6a6
**標題：** D-009: deny/auto permission message consistency fix
**開立：** task_pr.py 2026-12-20 00:27:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-009
**From:** lead（wD:pT）
**To:** swe-20261865
**Assignee:** swe-20261865
**Background:** backlog D-009 列為 Pending、Low（line 228），deny／auto 路徑之拒絕／放行訊息結尾仍附「Manual 模式：需逐次核准」，與 `--permission-prompts deny`／`auto` 語意矛盾（疑似共用 Manual reason 字串，D-006 未涵蓋）。非功能缺陷（deny／放行行為正確、AC-153-01／11 PASS），屬文案一致性缺陷，需修正訊息字串使其與當前模式一致。
**Scope:** 找出產生「…：Manual 模式：需逐次核准」訊息的程式碼位置（permission-prompts deny/auto 路徑），將該訊息改為與當前 deny/auto 模式一致的字串（不再提及 Manual 模式）。依 AGENTS.md 模組化規則（一個功能一個檔＋顯式清單一行一筆，字母序插入，禁止檔尾附加；main.rs/lib.rs ≤200 行、其他 .rs ≤800 行、單一函式 ≤100 行、inline tests ≤30 行）；測試放對應 tests.rs，不動既有實作檔（除非為修復必須）。
**Acceptance Criteria:** `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（CI 仍為最終判定）；deny／auto 路徑的拒絕／放行訊息不再結尾附「Manual 模式：需逐次核准」。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/D-009-swe-20261865/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/D-009-swe-20261865/docs/notes/swe/D-009.md — 有就讀之前被退回時 swe 自己寫的筆記，不要重犯；無則繼續。
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/D-009-swe-20261865/oh-my-moda/docs/requirements/backlog.md — 確認 D-009 列為 Pending、Low。
3. 在 worktree 的 oh-my-moda 內，搜尋「Manual 模式：需逐次核准」字串，找出所有產生該訊息的程式碼位置，依 AGENTS.md 模組化規則修正為與 deny/auto 模式一致的訊息（Edit 前必先 Read，old_string 從 Read 輸出逐字複製；新增測試放對應 tests.rs，不動既有實作檔除非為修復必須）。
4. 在 worktree 的 oh-my-moda 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過（使用者 2026-12-14；CI 仍為最終判定；本機不編譯僅確認程式碼就緒，build/test 由 GitHub Actions 判定）。
5. commit（訊息必含 D-009）→ python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-009 --title "D-009: deny/auto permission message consistency fix" --body-file -（stdin 餵 PR 說明＝原合併單內容；推分支、開 task PR、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-009-merge-platform.md；不直接執行 gh、不設定 committer identity、不 prompt platform）。
**Notes:** 不載入任何 skill（專案 skill oh-my-moda-workflow 例外，查流程規則時可讀）；只改自己改的檔；不用 herdr 直接給 wD:p12（guard 擋）；送 coordinator 的訊息僅限三類（回答本人問題／上報使用者／【版本更新】），本單不送 coordinator；swe 完工＝已 commit 且已以 task_pr.py 開 task PR（PR 紀錄 handoff/D-009-merge-platform.md）；推進器會關 tab；agent 狀態 done/idle 只代表閒置、不代表完工；閒置但未完工者用 herdr agent prompt 催它繼續 改 code→commit→task_pr.py 開 PR。
