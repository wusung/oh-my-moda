**Task ID:** MAIN-CI-fail-76e62cc69c36（PR 檢查沒過，修正）
**From:** 推進器（swe-fix-start.sh，自動）
**To:** swe-20262257
**Background:** MAIN-CI-fail-76e62cc69c36 的 task PR 檢查沒過（merge-guard／CI／review，合入 main 前擋下）：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-verify-fail.md。原 dev-N 交接後已關 tab，由你接手修正；PR 保持開著，重推後同一張 PR 更新、重新 review。
**分支／worktree（main CI 壞了，推進器已從 origin/main 新開；第一次開 PR 須帶 --title 與 --body-file）：** MAIN-CI-fail-76e62cc69c36-swe-20262257 ／ /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257
**需求釐清結論（PM，有則以此為準）：** （無：失敗分類為實作缺陷，依退回檔修正）
**範圍規則：** 只修本任務的問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件**不實作**，在 PR 說明逐條說明未做的原因。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-verify-fail.md，找出失敗項目與建議修正點；Read PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-merge-platform.md 的驗收條件。
2b. 寫筆記（使用者 2026-12-13：「學生自己寫，在看結果的時候寫筆記」）：Read /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257/docs/notes/swe/MAIN-CI-fail-76e62cc69c36.md（有就讀：之前各輪的筆記，不要重犯），再用 Edit／Write 在檔尾加一節 `## 2026-12-23 swe-20262257`：**結果**（退回項目，引用 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-verify-fail.md 原文一兩行）、**根因**（為什麼前一輪會錯）、**教訓**（下一輪／其他任務該怎麼做）。各寫 1～3 行、只寫事實，不寫「已修正」之類的自評。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257 修正（用 Edit／Write 工具改 /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257 底下的絕對路徑，先 Read 再 Edit）；改完在 /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257/oh-my-moda 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`（貼最後的 test result 行；有失敗先修到通過；CI 仍為最終判定，使用者 2026-12-14），再 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257 commit -m "MAIN-CI-fail-76e62cc69c36: <修正說明>" -- <檔案…> docs/notes/swe/MAIN-CI-fail-76e62cc69c36.md`（筆記與修正同一個 commit）。
4. 重推：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-76e62cc69c36 --body-file - <<'EOF'` …PR 說明… `EOF`（Task ID、分支 MAIN-CI-fail-76e62cc69c36-swe-20262257、worktree /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257、本次修正與原因、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257 log --oneline main..HEAD`、驗收條件；不帶 --body-file 則沿用原說明），看最後一行 TASKPR OPEN（腳本推分支、更新同一張 PR、改寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-76e62cc69c36-merge-platform.md）。與 main 衝突：先 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-76e62cc69c36-swe-20262257 merge main` 解衝突（不要 rebase）。
5. TASKPR OPEN 後本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow，流程規則正本：/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §1、handoff.md §4.1）；不送 coordinator。

**Lead 裁決（2026-12-23 03:23）：測試編譯錯誤併入本 PR 一起修，不必等 triage。**
- 理由：main 同時有 lint 與測試編譯兩種失敗，分兩張 PR 會互相卡住，兩張的 CI 都過不了。
- 範圍：`crates/oh-my-moda-agent/src/classifier/tests.rs` 的 `Some("mock")` 改為 `"mock"`，保留這個改動，不要還原。只改這一處測試，不改產品碼。
- 成因：#611（D-125）的測試與 #609（SA-180）改的函式簽名，各自通過，合在一起才編譯失敗。
- commit 分開：純搬移與測試修正各一個 commit，訊息都以 `MAIN-CI-fail-76e62cc69c36: ` 開頭。PR 說明寫明兩件事與上述理由。這是「純搬移不夾帶其他改動」的例外，由 lead 核准。
- 測試通過就立刻開 PR，不再等其他事。main 若又前進，只有出現衝突或 lint 超標時才再併 main。
