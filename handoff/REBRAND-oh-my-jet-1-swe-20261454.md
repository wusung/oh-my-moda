**Task ID:** REBRAND-oh-my-jet-1（PR #155 因改動 docs/changelog.md 出版文件被判 user-merge 卡住）

**From:** lead（wD:pT）

**To:** swe-20261454（pane wD:p1AJ，tab wD:t192）

**Task:** REBRAND-oh-my-jet-1：PR #155（分支 `REBRAND-oh-my-jet-1-swe-20261384`）review 已 PASS，但因 `docs/changelog.md` 為出版文件（只由 PM 寫），被判 user-merge 而卡住。coordinator 裁決：派 swe 在原分支還原 `docs/changelog.md` 至 main 版（changelog 文字交 PM 出版時處理，task PR 不得碰出版文件），然後以 `task_pr.py open REBRAND-oh-my-jet-1` 重推（同一張 PR #155 更新，重新 review）。

**分支／worktree（沿用，不另開）：** `REBRAND-oh-my-jet-1-swe-20261384` ／ `/home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384/oh-my-moda`

**驗收條件（維持原 PR #155 說明）：**
- 產品顯示名稱、歡迎框標題已改為 oh my jet；不再顯示「Welcome to Claude Code!」。
- `--version` 輸出 `oh-my-moda-cli <version>`（crate 名，第二批不變）。
- `docs/usage.md` 已全用 `ommd`，無 `oh my moda` / `Welcome to Claude Code` 品牌字串。
- `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 均通過（CI 仍為最終判定）。
- task PR 已重推，同一張 PR #155 更新，重新 review；**純文件：是**。
- `docs/changelog.md` 已還原至 main 版（task PR 不得改出版文件）。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384/docs/notes/swe/REBRAND-oh-my-jet-1.md`（之前各輪筆記，不要重犯：重推前必須再次以 `git merge main` 確認本地可合併，並以 `task_pr.py` 一併寫入完整 PR 說明（含純文件標記、驗收條件與 `git log --oneline main..HEAD`）；重推前必須本地跑通 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`）。
2. 在 `/home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384/oh-my-moda` 執行 `git checkout main -- docs/changelog.md`（還原 changelog 至 main 版；**不得用 `origin/` 遠端參照，使用本地 `main` ref**；changelog 文字交 PM 出版時處理）。僅還原本任務相關的 changelog 改動，不碰其他檔案。
3. 於 `docs/notes/swe/REBRAND-oh-my-jet-1.md` 檔尾加一節 `## 2026-12-16 swe-20261454`：**結果**（退回項目，引用 /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-verify-fail.md 原文一兩行）、**根因**（為什麼前一輪會錯）、**教訓**（下一輪該怎麼做），各 1～3 行、只寫事實，不寫「已修正」之類自評。
4. 在該 worktree 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`（貼最後的 test result 行；有失敗先修到通過；CI 仍為最終判定，使用者 2026-12-14）。本機不編譯 build／install／clippy（cargo 閘門擋），`oh-my-moda-wt/` 底下僅放行 check／test。
5. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20261384/oh-my-moda commit -m "REBRAND-oh-my-jet-1: 還原 docs/changelog.md 至 main 版（出版文件交 PM），補撰 swe-20261454 筆記，重推 PR #155" -- docs/changelog.md docs/notes/swe/REBRAND-oh-my-jet-1.md`（筆記與修正同一個 commit；訊息必含 Task ID）。
6. 重推：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REBRAND-oh-my-jet-1`（stdin 餵 PR 說明＝原合併單內容；腳本推分支、更新同一張 PR #155、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-merge-platform.md；不直接執行 gh、不 prompt platform）。若與 main 衝突，先於該 worktree `git merge main` 解衝突（不要 rebase／force），再 commit 並重推。
7. TASKPR OPEN 後本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會開 review tab 審查，review PASS 後由 platform 以 pr-merge.sh 合入 main。

**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，流程規則正本：/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/handoff.md §4.1）；不送 coordinator；不 prompt 自己。

**證據（派工時）：** `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --oneline` → `c34890d3 backlog: 標 14 項已合併 PR 為 Deployed（BACKLOG-merged-pending-20261216）`。
