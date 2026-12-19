**Task ID:** D-008
**PR:** #407 https://github.com/wusung/oh-my-moda/pull/407
**分支：** D-008-swe-20261862
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-008-swe-20261862
**Head：** ab3fbb33a67df61d9590b5aae14fa3dced035544
**標題：** D-008: session list and resume id fix
**開立：** task_pr.py 2026-12-20 00:05:42（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-008
**From:** lead（wD:pT）
**To:** swe-20261864
**Assignee:** swe-20261864
**Background:** backlog D-008 列為 Pending、Medium（line 227），`--resume` 非互動須帶 id／name，但 `ommd session list` 僅列 background sessions，`--print` session 的 id 無從取得；續接實質僅 `--continue` 可用，需修復 `session list` 增列前台／非互動 session（含 id、起訖時間），或 `--resume` 非互動無參數時取最近一筆並印出 id。
**Scope:** 修改 ommd session list / resume 相關代碼，讓非互動 `--print` 建立的 session 可在 `ommd session list` 中取得 id，並能透過 `ommd --resume <id>` 非互動續接。依 AGENTS.md 模組化規則（一個功能一個檔＋顯式清單一行一筆，字母序插入，禁止檔尾附加；main.rs/lib.rs ≤200 行、其他 .rs ≤800 行、單一函式 ≤100 行、inline tests ≤30 行）；測試放對應 tests.rs，不動既有實作檔（除非為修復必須）。
**Acceptance Criteria:** `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過（CI 仍為最終判定）；`--print` 跑一輪後 `ommd session list` 可見該 session 並取得 id；`ommd --resume <id>` 非互動續接成功。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/D-008-swe-20261862/oh-my-moda
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/D-008-swe-20261862/docs/notes/swe/D-008.md — 有就讀之前被退回時 swe 自己寫的筆記，不要重犯；無則繼續。
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/D-008-swe-20261862/oh-my-moda/docs/requirements/backlog.md — 確認 D-008 列為 Pending、Medium。
3. 在 worktree 的 oh-my-moda 內，依 AGENTS.md 模組化規則實作 session list / resume 修復（新增檔放對應位置，測試放對應 tests.rs，不動既有實作檔；無則修改既有相關檔，Edit 前必先 Read，old_string 從 Read 輸出逐字複製）。
4. 在 worktree 的 oh-my-moda 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過（使用者 2026-12-14；CI 仍為最終判定；本機不編譯僅確認程式碼就緒，build/test 由 GitHub Actions 判定）。
5. commit（訊息必含 D-008）→ python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-008 --title "D-008: session list and resume id fix" --body-file -（stdin 餵 PR 說明＝原合併單內容；推分支、開 task PR、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-008-merge-platform.md；不直接執行 gh、不設定 committer identity、不 prompt platform）。
**Notes:** 不載入任何 skill（專案 skill oh-my-moda-workflow 例外，查流程規則時可讀）；只改自己改的檔；不用 herdr 直接給 wD:p12（guard 擋）；送 coordinator 的訊息僅限三類（回答本人問題／上報使用者／【版本更新】），本單不送 coordinator；swe 完工＝已 commit 且已以 task_pr.py 開 task PR（PR 紀錄 handoff/D-008-merge-platform.md）；推進器會關 tab；agent 狀態 done/idle 只代表閒置、不代表完工；閒置但未完工者用 herdr agent prompt 催它繼續 改 code→commit→task_pr.py 開 PR。

**已合入：** PR #407 e4117e3bccddfd6e418fc712238401b05ed89fdf（pr_merge.py）
