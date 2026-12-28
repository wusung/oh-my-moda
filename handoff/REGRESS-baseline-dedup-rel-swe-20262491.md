**Task ID:** REGRESS-baseline-dedup（PR 檢查沒過，修正）
**From:** 推進器（swe-fix-start.sh，自動）
**To:** rel-swe-20262491
**Background:** REGRESS-baseline-dedup 的 task PR 檢查沒過（merge-guard／CI／review，合入 main 前擋下）：/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-baseline-dedup-verify-fail.md。原 dev-N 交接後已關 tab，由你接手修正；PR 保持開著，重推後同一張 PR 更新、重新 review。
**分支／worktree（沿用，不另開）：** REGRESS-baseline-dedup ／ /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup
**需求釐清結論（PM，有則以此為準）：** （無：失敗分類為實作缺陷，依退回檔修正）
**範圍規則：** 只修本任務的問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件**不實作**，在 PR 說明逐條說明未做的原因。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-baseline-dedup-verify-fail.md，找出失敗項目與建議修正點；Read PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-baseline-dedup-merge-platform.md 的驗收條件。
2b. 寫筆記（使用者 2026-12-13：「學生自己寫，在看結果的時候寫筆記」）：Read /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup/docs/notes/swe/REGRESS-baseline-dedup.md（worktree 根目錄的外層 docs/，不是 /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup/oh-my-moda/docs/；有就讀：之前各輪的筆記，不要重犯），再用 Edit／Write 在同一個檔（/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup/docs/notes/swe/REGRESS-baseline-dedup.md）檔尾加一節 `## 2026-12-26 rel-swe-20262491`：**結果**（退回項目，引用 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-baseline-dedup-verify-fail.md 原文一兩行）、**根因**（為什麼前一輪會錯）、**教訓**（下一輪／其他任務該怎麼做）。各寫 1～3 行、只寫事實，不寫「已修正」之類的自評。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup 修正（用 Edit／Write 工具改 /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup 底下的絕對路徑，先 Read 再 Edit）；改完在 /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup/oh-my-moda 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`（貼最後的 test result 行；有失敗先修到通過；CI 仍為最終判定，使用者 2026-12-14），再 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup commit -m "REGRESS-baseline-dedup: <修正說明>" -- <檔案…> /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup/docs/notes/swe/REGRESS-baseline-dedup.md`（筆記與修正同一個 commit）。
4. 重推：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-baseline-dedup --body-file - <<'EOF'` …PR 說明… `EOF`（Task ID、分支 REGRESS-baseline-dedup、worktree /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup、本次修正與原因、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup log --oneline main..HEAD`、驗收條件；不帶 --body-file 則沿用原說明），看最後一行 TASKPR OPEN（腳本推分支、更新同一張 PR、改寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-baseline-dedup-merge-platform.md）。與 main 衝突：先 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-baseline-dedup merge main` 解衝突（不要 rebase）。
5. TASKPR OPEN 後本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow，流程規則正本：/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §1、handoff.md §4.1）；不送 coordinator。

**停放（lead 裁決）：** 結案為取消，不重派、不重開 PR（PR #864 已關閉；理由見 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-baseline-dedup-qa.md「lead 裁決」，後續由 coordinator 以 pr/* 處理）。
