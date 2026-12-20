**Task ID:** SA-209-swe-ommd-edit-failure-defect
**From:** lead（wD:pT）
**To:** swe-20261858
**Assignee:** swe-20261858
**Background:** backlog SA-209-swe-ommd-edit-failure-defect 列為 Pending、High（line 335），ommd agent 在 SA-209-swe-ommd worktree 嘗試修改 MCP 設定參數時 Edit 指令失敗，回報 "String not found in file"，可能為檔案格式差異（換行、編碼）或 agent 未先 Read 檔案即嘗試 Edit，導致 agent 卡在重試中，違反 AGENTS.md §4.1 B.2，需調查並解決 Edit 指令失敗問題。
**Scope:** 調查 SA-209-swe-ommd worktree 及相關 MCP 設定檔的行尾/編碼/內容，確認 Edit 失敗根因；修復 ommd 編輯相關機制（確保 Edit 前必先 Read、old_string 從同一輪 Read 輸出逐字複製、處理編碼/換行差異），避免 agent 卡在重試。依 AGENTS.md 模組化規則（一個功能一個檔＋顯式清單一行一筆，字母序插入，禁止檔尾附加；main.rs/lib.rs ≤200 行、其他 .rs ≤800 行、單一函式 ≤100 行、inline tests ≤30 行）；測試放對應 tests.rs，不動既有實作檔（除非為修復必須）。
**Acceptance Criteria:** `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（CI 仍為最終判定）；ommd Edit 指令對 MCP 設定檔不再回傳 "String not found in file"，不導致 agent 卡在重試。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-209-swe-ommd-edit-failure-defect-swe-20261858/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-209-swe-ommd-edit-failure-defect-swe-20261858/docs/notes/swe/SA-209-swe-ommd-edit-failure-defect.md — 有就讀之前被退回時 swe 自己寫的筆記，不要重犯；無則繼續。
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-209-swe-ommd-edit-failure-defect-swe-20261858/oh-my-moda/docs/requirements/backlog.md — 確認 SA-209-swe-ommd-edit-failure-defect 列為 Pending、High。
3. 在 worktree 的 oh-my-moda 內，依 AGENTS.md 模組化規則實作 Edit 失敗修復（新增檔放對應位置，測試放對應 tests.rs，不動既有實作檔；無則修改既有相關檔，Edit 前必先 Read，old_string 從 Read 輸出逐字複製）。
4. 在 worktree 的 oh-my-moda 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過（使用者 2026-12-14；CI 仍為最終判定；本機不編譯僅確認程式碼就緒，build/test 由 GitHub Actions 判定）。
5. commit（訊息必含 SA-209-swe-ommd-edit-failure-defect）→ python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-209-swe-ommd-edit-failure-defect --title "SA-209: ommd Edit command failure fix" --body-file -（stdin 餵 PR 說明＝原合併單內容；推分支、開 task PR、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-209-swe-ommd-edit-failure-defect-merge-platform.md；不直接執行 gh、不設定 committer identity、不 prompt platform）。
**Notes:** 不載入任何 skill（專案 skill oh-my-moda-workflow 例外，查流程規則時可讀）；只改自己改的檔；不用 herdr 直接給 wD:p12（guard 擋）；送 coordinator 的訊息僅限三類（回答本人問題／上報使用者／【版本更新】），本單不送 coordinator；swe 完工＝已 commit 且已以 task_pr.py 開 task PR（PR 紀錄 handoff/SA-209-swe-ommd-edit-failure-defect-merge-platform.md）；推進器會關 tab；agent 狀態 done/idle 只代表閒置、不代表完工；閒置但未完工者用 herdr agent prompt 催它繼續 改 code→commit→task_pr.py 開 PR。
