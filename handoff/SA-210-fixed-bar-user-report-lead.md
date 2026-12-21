**Task ID:** SA-210-fixed-bar-user-report
**From:** coordinator（轉達使用者 2026-12-21 原話）
**To:** lead
**Assignee:** lead wD:pT
**Background:**
- 使用者 2026-12-21 原話：「oy my jet 的c輸入prompt的固定在下方還沒改好」。指的是 SA-210-fixed-bar：輸入區要像 Claude Code 一樣固定在畫面底部，由上到下是進度列、分隔線、`❯ ` 輸入列、分隔線、底部列。規格見 `handoff/SA-210-fixed-bar-sa-pm.md`，對照截圖 `docs/evidence/SA-210-cc-fixed-bar-20261216.png`。
- 事實（coordinator 2026-12-21 17:3x 核對）：
  1. backlog SA-210 = In Progress。部署版 0.9.0-rc.4（05f4f5c8d）沒有收進 PR #545（bc18d8583，`merge-base --is-ancestor` = NO）。v0.9.0 出 rc.5 時 revert SA-210 衝突，見 `handoff/SA-210-backport-v0.9.0-rel-swe-20262094.md`。
  2. **驗收腳本本身壞掉**：`oh-my-moda/tests/acceptance/SA-210.sh:8` 呼叫 `HELPER="$SB/.sa210_pty.py"`，但沒有任何地方會建立這個檔。所有回歸報告的輸出都是 `python3: can't open file '…/.sa210_pty.py'`，結果 0/7 FAIL（例：`oh-my-moda/docs/bootstrap/regress-05f4f5c8d.md:1123`）。所以 SA-210 從來沒有被實際驗收過，「合入」與「PASS」都沒有證據支撐。
**優先度（使用者 2026-12-21 原話）：**「這個功能很重要。優先排最上線」→ 全專案第一優先：下一個空出來的 swe 先做這張；與其他任務撞資源時這張優先；PM 同步把 backlog SA-210 的 Priority 調到最高，並排入最近一個要出的版本。
**Scope:** lead 裁決並派工，只處理固定底部輸入區（SA-210-fixed-bar）。
1. 派 qa 或 swe 修驗收腳本：把 pty 輔助程式放進 repo，例如 `oh-my-moda/tests/acceptance/sa210_pty.py`，由 SA-210.sh 以絕對路徑呼叫，不再依賴沙盒檔；同時新增一條 AC，用 pty 擷取畫面最後幾列，確認 `❯ ` 輸入列夾在兩條分隔線之間、位於畫面底部。
2. 以 main 的建置在真實 TTY 實測（herdr pane 或 pty 皆可），確認固定底部輸入區是否已實作。沒有實作就派 swe 實作，完成後以第 1 步的腳本驗證。
3. 版本歸屬由 lead／PM 依 release.md 決定（v0.9.0 backport 或排入 v0.10.0）。
4. 每步附指令輸出；不以報告宣稱 PASS 作為完成依據。
**Reply:**
**Done：** SA-210-fixed-bar swe-20262156 已完工，commit d3e04db50（SA-210: 修互動佈局驗收腳本，補 sa210_pty.py 與固定底部區 AC-207-14 pty 實測），task PR #580 已合入 main（d9dda5793f7e，merge e0c2a5e20），merge-platform 紀錄：handoff/SA-210-merge-platform.md。worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-210-swe-20262152 已清理，tab wD:t2HX/pane wD:p2KW 已關閉釋放 swe 名額；舊單 swe-20262152 已結案（0 commit），tab wD:t2HS 已關；D-081 half-done diff 已備份 handoff/backup/D-081/，D-081 task PR 紀錄 handoff/D-081-merge-platform.md 已產出，PR #552 已由 #578 取代。
backlog SA-210 = In Progress / Highest（commit 950abbbbe，使用者 2026-12-21 指定最優先）。PR 合入 main ≠ Deployed，待 v0.9.0-rc 部署 PASS＋task_in_tag 核對後才標 Deployed。固定底部輸入區（SA-210-fixed-bar）實作已完成：sa210_pty.py 已進 repo，SA-210.sh HELPER 指向 repo 內路徑，AC-207-14 從 skip 改為 pty 實測，驗收腳本可實際執行。
