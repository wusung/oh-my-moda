**Task ID:** SA-173
**PR:** #109 https://github.com/wusung/oh-my-moda/pull/109
**分支：** SA-173-swe-20261303
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303
**Head：** 0d6da7bec3e20a70e42cd796f470a887cbc53135
**標題：** SA-173: disableBypassPermissionsMode/disableAutoMode managed 閘門
**開立：** task_pr.py 2026-12-14 03:11:39（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-173
**From:** 推進器派工
**To:** swe-N（wD:pZ4，tab swe-20261303）
**Assignee:** swe-N（swe-20261303）
**Background:** backlog Pending High（line 254）。SA-173 為 CC 對齊系列：managed 政策閘門 `permissions.disableBypassPermissionsMode` 與 `disableAutoMode`（top-level ＋ `permissions.disableAutoMode` 別名），設為 `"disable"` 時鎖定自我放行模式（bypassPermissions / Auto），any-true-wins 不可覆寫、fallback 固定 Manual、機讀警告行、`/permissions` 可見性。PM 已裁決 OQ-1～OQ-8（見 handoff/SA-172-175-pm-ruling.md：fallback=Manual；prompts:auto 納入 bypass 閘門；歧義值 fail-closed；defaultMode 別名另案；無熱更新；閘門不產生 denial 事件），里程碑 M3，不構成實作授權，現由 Lead 排程派工。SA-174/175 已 Done Deployed，依賴滿足。
**Scope:** 在 worktree `SA-173-swe-20261303`（branch `SA-173-swe-20261303`，基底 main `06fb90a0`）內實作 REQ-173：兩閘門鍵解析（permissions.disableBypassPermissionsMode；disableAutoMode top-level 與 permissions.disableAutoMode 別名，兩處同時出現取 OR）；any-true-wins（managed 層 ∪ 被採用的 file 層，任何一層設 false 不得解除）；歧義值 fail-closed（非 "disable"/false → 啟用＋警告）；bypass 閘門（mode=BypassPermissions → effective Manual，--dangerously-skip-permissions 被忽略，prompts:auto 亦約束）；auto 閘門（mode=Auto → effective Manual）；閘門互相獨立；fallback 固定 Manual；啟動 stderr 單行機讀警告 `warning: permission-mode-gate key=<鍵> source=<來源檔絕對路徑> requested=<原始 mode> fallback=Manual`（單行、無 ANSI、無憑證／settings 內容／env 值，stderr 僅，不汙染 stdout JSON）；`/permissions` 輸出閘門狀態行；向後相容（未設任一鍵時行為逐位元一致）。閘門發生於 mode 進入決策矩陣（permission.rs::decide()）之前。不實作 `--dangerously-skip-permissions`（REQ-019 另案）、`permissions.defaultMode`（別名另案）、Shift+Tab/UI（ommd 無）、auto 分類器（不存在）、熱更新（OQ-5 否）、deny 語義變更（REQ-128/153）。
**Acceptance Criteria:** AC-173-01～AC-173-13 全數通過（見 REQ-173 §驗收條件）：bypass 閘門基本＋stderr 含 permission-mode-gate；跨層 any-true-wins；auto 閘門＋別名；閘門獨立；歧義值 fail-closed；deny 不變；零新增請求（mock transport 計數）；向後相容（cargo test --workspace 全數通過，啟動輸出無差異）；警告僅 stderr 且無機密；/permissions 可見性；mode 入口封鎖；fail-closed 疊加無 panic；prompts=auto 納入閘門。
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303/oh-my-moda`（程式碼）；交接單 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-173-swe-20261303.md`
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303/docs/notes/swe/SA-173.md`（有則讀取：之前被退回時 swe 自己寫的筆記，不要重犯；不存在則跳過此步，繼續步驟 2）。
2. Read `/home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303/oh-my-moda/crates/oh-my-moda-config/src/settings.rs`（PermissionsSettings、PermissionMode 列舉，line 276 附近；load_with_report managed＋file 層讀取）與 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303/oh-my-moda/crates/oh-my-moda-config/src/permission.rs`（decide() 矩陣，line 413-417 Auto/BypassPermissions → Allow），確認插入點。
3. Edit settings.rs：新增兩閘門鍵欄位與解析（值為字串 "disable" 啟用；false 或缺席不啟用；其他一切值視為啟用＋警告；any-true-wins 於 managed ∪ 採用的 file 層）。
4. Edit permission.rs：在 decide() 之前插入閘門判定（effective mode 回退 Manual；bypass/prompts:auto 約束；閘門發生於決策矩陣之前）；歧義值與內部錯誤均 fail-closed（不 panic、不放行）。
5. Edit：實作啟動 stderr 單行機讀警告（無 ANSI、無憑證，stderr 僅）；Edit slash_commands.rs 讓 `/permissions` 輸出閘門狀態行（啟用時含閘門鍵名與來源層；未啟用時明示未啟用）。
6. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-173-swe-20261303 commit -m "SA-173: 實作 disableBypassPermissionsMode/disableAutoMode managed 閘門（REQ-173）" -- <改過的程式碼檔案…>`，貼 `git log -1 --stat` 真實輸出（本機不編譯，build／test 由 GitHub Actions 判定）。
7. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-173 --title "SA-173: disableBypassPermissionsMode/disableAutoMode managed 閘門" --body-file -`，stdin 餵 PR 說明＝原合併單內容；貼真實輸出（推分支、開 task PR、寫 PR 紀錄 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-173-merge-platform.md`）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；commit 訊息必含 Task ID；swe 不跑 cargo test、不寫測試報告／QA、不合併、不移除 worktree（推進器開 review tab 審查，merge-guard／CI／review 通過由 pr-merge.sh 合入 main，release.sh 再出版）；衝突或退回時推進器會通知在原分支處理。交接單在主 tree `/home/ubuntu/Workspace/oh-my-moda/handoff/`，程式碼一律用 worktree 絕對路徑。
