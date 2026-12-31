**Task ID:** MAIN-CI-fail-e020de5f27f4（PR 檢查沒過，修正）
**From:** 推進器（swe-fix-start.sh，自動）
**To:** swe-20262803
**Background:** MAIN-CI-fail-e020de5f27f4 的 task PR 檢查沒過（merge-guard／CI／review，合入 main 前擋下）：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e020de5f27f4-verify-fail.md。原 dev-N 交接後已關 tab，由你接手修正；PR 保持開著，重推後同一張 PR 更新、重新 review。
**分支／worktree（main CI 壞了，推進器已從 origin/main 新開；第一次開 PR 須帶 --title 與 --body-file）：** MAIN-CI-fail-e020de5f27f4-swe-20262803 ／ /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803
**需求釐清結論（PM，有則以此為準）：** （無：失敗分類為實作缺陷，依退回檔修正）
**範圍規則：** 只修本任務的問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件**不實作**，在 PR 說明逐條說明未做的原因。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e020de5f27f4-verify-fail.md，找出失敗項目與建議修正點；Read PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e020de5f27f4-merge-platform.md 的驗收條件。
2b. 寫筆記（使用者 2026-12-13：「學生自己寫，在看結果的時候寫筆記」）：Read /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803/docs/notes/swe/MAIN-CI-fail-e020de5f27f4.md（worktree 根目錄的外層 docs/，不是 /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803/oh-my-moda/docs/；有就讀：之前各輪的筆記，不要重犯），再用 Edit／Write 在同一個檔（/home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803/docs/notes/swe/MAIN-CI-fail-e020de5f27f4.md）檔尾加一節 `## 2027-01-01 swe-20262803`：**結果**（退回項目，引用 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e020de5f27f4-verify-fail.md 原文一兩行）、**根因**（為什麼前一輪會錯）、**教訓**（下一輪／其他任務該怎麼做）。各寫 1～3 行、只寫事實，不寫「已修正」之類的自評。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803 修正（用 Edit／Write 工具改 /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803 底下的絕對路徑，先 Read 再 Edit；編譯檢查在 /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803 內跑 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check <crate>`，可未 commit，本機名額有空用本機、滿了改用 GitHub）；改完先 commit：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803 commit -m "MAIN-CI-fail-e020de5f27f4: <修正說明>" -- <檔案…> /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803/docs/notes/swe/MAIN-CI-fail-e020de5f27f4.md`（筆記與修正同一個 commit）；再於 /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803 內跑 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>`（GitHub 執行，約 2 分鐘，Bash timeout 600000；只跑相關測試，全套由 CI 跑，本機不跑 cargo），最後一行 QUICK PASS 才往下，FAIL 就修正後再 commit 重跑。
4. 重推：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open MAIN-CI-fail-e020de5f27f4 --body-file - <<'EOF'` …PR 說明… `EOF`（Task ID、分支 MAIN-CI-fail-e020de5f27f4-swe-20262803、worktree /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803、本次修正與原因、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803 log --oneline main..HEAD`、驗收條件；不帶 --body-file 則沿用原說明），看最後一行 TASKPR OPEN（腳本推分支、更新同一張 PR、改寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e020de5f27f4-merge-platform.md）。與 main 衝突：先 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-e020de5f27f4-swe-20262803 merge main` 解衝突（不要 rebase）。
5. TASKPR OPEN 後本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，流程規則正本：/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §1、handoff.md §4.1）；不送 coordinator。

### Lead 結案（2027-01-01）：無需修正

- 該次 main CI 只有 `lint` 失敗，已由 `9c9152be1` 修好；依據見 `/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-e020de5f27f4-verify-fail.md` 末節。
- 核對：worktree `git status --short` 無輸出，相對 main 沒有 commit，沒有需要保存的內容。

**Done：** 不開 PR。

**停放（lead 裁決）：** 無需修正，不開 PR；關閉分頁釋放名額，worktree 保留。
