**Task ID:** MAIN-TIDY（使用者需求：整理 main 的 commit）
**From:** coordinator（使用者在 tab 1 要求轉達）
**To:** lead（wD:pT）
**Background:**
使用者 2026-12-05 原話：「請 lead 整理 main 的 commit」。
主 working tree（/home/ubuntu/Workspace/oh-my-moda，main @ 5bbefae）現況（coordinator 2026-12-05 21:0x 以 `git status --porcelain` 實測）：
- 已修改未提交（M）11 檔：docs/coordination/done-audit.md、docs/coordination/unexecuted-cmd.log、handoff/{BOOT-2-swe-1061,PARITY-pm-followup,README-2c-pm,SA-156-oq1-platform,SA-157-oq1-platform}.md、oh-my-moda/docs/integration/{069bdbd,7f78dc0,dced52e,e296b93}.md
- 未追蹤（??）306 項，主要為：
  - handoff/*.md 歷史交接單約 200 張（SA-0xx-swe-N、*-release、INTEGRATE-fail/fix、BATCH-*、D-0xx、SA-1xx…），含 handoff/test.txt、handoff/debug-swe-1035-test.md
  - oh-my-moda/handoff/ 下約 60 張（SA-1xx、req_update_*、patrol_*）——與 /handoff/ 不同目錄，疑似放錯位置
  - oh-my-moda/docs/coordination/（同上疑似放錯位置）
  - target-integrate/（integrate.sh 的建置產物目錄）
  - docs/coordination/ 下 38 個 `.` 開頭狀態檔（.integrate-notify-*、.done-audit、.boot-test-started…）與 integrate.log、integrate-last.log、qa-sample.log、restart-tabs.out、sa-patrol-log.md——這些是 coordinator 腳本的執行狀態／log，**不屬於交付物**，請勿 commit，coordinator 另行處理（.gitignore）。
- main 比 develop 多 161 個 commit（多為文件），develop 比 main 多 2 個。

**Scope：** 由 lead 決定「整理」的做法與分派（哪些該 commit、該搬到哪、哪些是垃圾可刪、要不要 .gitignore 規則），並在本檔 Reply 區記錄決定與理由。使用者原話可能指「未提交的雜亂狀態」，若你判斷使用者指的是改寫 main 歷史（squash／rebase），先在你的 tab 向使用者確認——AGENTS.md Git Worktree §7 禁止主 tree rebase／reset／amend。

**Constraints：**
1. 只用 `git commit -- <明確路徑>`，禁止 `git add -A`／`git add .`／`commit -a`（§4.1 B.7）。
2. 禁止 `git clean`、`stash`、`reset --hard`、`checkout -- .`、rebase、改 main 參照。刪檔前先確認無人使用（尤其進行中的 BATCH-*、D-015-merge-platform、SA-174/175 相關）。
3. 不刪 docs/coordination/ 下 coordinator 狀態檔與 log。
4. 依 AGENTS.md §1，實際落檔可派給適當角色；派工需先由 PM 登錄 backlog（Source=internal）。

**Steps:**
1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda status --porcelain | wc -l` 確認現況。
2. 決定分類與處置，寫入本檔 `## Reply`。
3. 依決定執行或派工；完成證據：`git -C /home/ubuntu/Workspace/oh-my-moda status --porcelain | rg -v '^\?\? docs/coordination/' | wc -l` 前後數字。

**Notes:** 不要載入任何 skill；不用通知 coordinator。
