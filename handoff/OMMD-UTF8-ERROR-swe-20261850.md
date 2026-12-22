**Task ID:** OMMD-UTF8-ERROR
**From:** lead（wD:pT）
**To:** swe-20261850
**Assignee:** swe-20261850
**Background:** backlog OMMD-UTF8-ERROR 列為 Pending、High（line 330），ommd 遇到 UTF-8 編碼錯誤：Grep(SA-207) 返回 'stream did not contain valid UTF-8'，需修復 ommd Grep 工具的 UTF-8 串流處理，使其正確處理無效 UTF-8 位元組而不回傳該錯誤。
**Scope:** 修改 ommd Grep 相關代碼，處理無效 UTF-8 串流，避免回傳 'stream did not contain valid UTF-8' 錯誤。依 AGENTS.md 模組化規則（一個功能一個檔＋顯式清單一行一筆，字母序插入，禁止檔尾附加；main.rs/lib.rs ≤200 行、其他 .rs ≤800 行、單一函式 ≤100 行、inline tests ≤30 行）；測試放對應 tests.rs，不動既有實作檔（除非為修復必須）。
**Acceptance Criteria:** `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過；Grep 對無效 UTF-8 輸入不再回傳 'stream did not contain valid UTF-8' 錯誤。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/OMMD-UTF8-ERROR-swe-20261850/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/OMMD-UTF8-ERROR-swe-20261850/docs/notes/swe/OMMD-UTF8-ERROR.md — 有就讀之前被退回時 swe 自己寫的筆記，不要重犯；無則繼續。
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/OMMD-UTF8-ERROR-swe-20261850/oh-my-moda/docs/requirements/backlog.md — 確認 OMMD-UTF8-ERROR 列為 Pending、High。
3. 在 worktree 的 oh-my-moda 內，依 AGENTS.md 模組化規則實作 Grep UTF-8 錯誤修復（新增檔放對應位置，測試放對應 tests.rs，不動既有實作檔；無則修改既有 Grep 相關檔，Edit 前必先 Read，old_string 從 Read 輸出逐字複製）。
4. 在 worktree 的 oh-my-moda 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過（使用者 2026-12-14；CI 仍為最終判定；本機不編譯僅確認程式碼就緒，build/test 由 GitHub Actions 判定）。
5. commit（訊息必含 OMMD-UTF8-ERROR）→ python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open OMMD-UTF8-ERROR --title "OMMD-UTF8-ERROR: Grep UTF-8 stream error" --body-file -（stdin 餵 PR 說明＝原合併單內容；推分支、開 task PR、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/OMMD-UTF8-ERROR-merge-platform.md；不直接執行 gh、不設定 committer identity、不 prompt platform）。
**Notes:** 不載入任何 skill（專案 skill oh-my-moda-workflow 例外，查流程規則時可讀）；只改自己改的檔；不用 herdr 直接給 wD:p12（guard 擋）；送 coordinator 的訊息僅限三類（回答本人問題／上報使用者／【版本更新】），本單不送 coordinator；swe 完工＝已 commit 且已以 task_pr.py 開 task PR（PR 紀錄 handoff/OMMD-UTF8-ERROR-merge-platform.md）；推進器會關 tab；agent 狀態 done/idle 只代表閒置、不代表完工；閒置但未完工者用 herdr agent prompt 催它繼續 改 code→commit→task_pr.py 開 PR。
