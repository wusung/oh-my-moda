**Task ID:** REBRAND-oh-my-jet-1（Redo：驗收失敗退回）
**From:** 推進器（swe-redo-start.sh，自動；Redo 專用 dev）
**To:** swe-20262146
**Background:** REBRAND-oh-my-jet-1 在 backlog 為 Redo（驗收或稽核未通過）。使用者 2026-12-06：「有 redo 要獨佔一個 dev，要保證 redo 要有人處理」。
**退回原因（先讀）：**
- 驗收檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/REBRAND-oh-my-jet-1.md
- 稽核紀錄：（無）
- backlog 該列 Notes：`rg -n "^\| REBRAND-oh-my-jet-1 \|" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
- REQ：（backlog 列內未標 REQ，依 Notes）
**分支／worktree：** REBRAND-oh-my-jet-1-swe-20262146 ／ /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20262146（已從 main 建好）
**需求釐清結論（PM，有則以此為準）：** （無：失敗分類為實作缺陷，依退回檔修正）
**範圍規則：** 只修本任務的問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件**不實作**，在 PR 說明逐條說明未做的原因。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. 讀上方退回原因，列出每一條不符合的驗收條件（附原文）；Read REQ 對應段落。
2b. 寫筆記（使用者 2026-12-13：學生看結果時自己寫）：Read /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20262146/docs/notes/swe/REBRAND-oh-my-jet-1.md（有就讀，之前各輪的筆記），在檔尾加一節 `## 2026-12-21 swe-20262146 Redo`：**結果**（QA／驗收退回項目，引用原文一兩行）、**根因**、**教訓**，各 1～3 行、只寫事實。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20262146 修正（用 Edit／Write 工具改 /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20262146 底下的絕對路徑，先 Read 再 Edit）；改完在 /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20262146/oh-my-moda 跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast`（貼最後的 test result 行；有失敗先修到通過；CI 仍為最終判定，使用者 2026-12-14），再 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20262146 commit -m "REBRAND-oh-my-jet-1: Redo <修正說明>" -- <檔案…> docs/notes/swe/REBRAND-oh-my-jet-1.md`（筆記與修正同一個 commit）。
4. 開 task PR：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REBRAND-oh-my-jet-1 --title "Redo <一句摘要>" --body-file - <<'EOF'` …PR 說明… `EOF`（Task ID、分支 REBRAND-oh-my-jet-1-swe-20262146、**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20262146、本交接單路徑、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/REBRAND-oh-my-jet-1-swe-20262146 log --oneline main..HEAD`、逐條對應退回原因的修正、驗收條件），看最後一行 TASKPR OPEN（腳本推分支、開 PR、寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/REBRAND-oh-my-jet-1-merge-platform.md）。
5. TASKPR OPEN 後本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow，流程規則正本：/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §1、handoff.md §4.1）；不送 coordinator；不改 backlog（狀態由 lead／PM 改）。
