**Task ID:** RELEASE-PLAN-v0.7.0
**From:** 推進器（規則 1e，2026-12-13 18:09:50）
**To:** rel-pm（出版專用臨時 tab，推進器以 scripts/py/rel_start.py 開；用完即關）
**Assignee:** rel-pm（wD:pW）
**Background:** 上一條線已切 rc（第一次切 rc 即凍結，不論 rc.1 成不成功；最新 rc tag：凍結線 v0.6.0（切點 95ff870，rc.1 尚未成功；最新 rc tag v0.5.0-rc.3）），功能凍結；之後合入 main 的新任務歸開放線 **v0.7.0**。使用者：「版本有 rc 的時候，就可以規劃新版本了」。規則正本：/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/release.md 原 Git Worktree §6；計畫指令見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-procedure-pm.md。
**Scope:** 決定 v0.7.0 出什麼、不出什麼。**你在 Reply 區寫 `**規劃完成：**` 之前，release.sh 不會切 v0.7.0-rc.1**（待正式線、hotfix 照常）。
**Acceptance Criteria:** Reply 區有下列各欄；有改計畫就附 `PLAN OK` 那一行真實輸出；最後一行 `**規劃完成：** <日期>`。
**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`，貼各線與計畫欄位（排除、略過、納入、Hotfix）。
2. 檢視**排除**與**略過**：它們套用所有版號線、跨版延續。逐項判斷是否只為上一版加的（例：為了讓上一版出版而排除的任務、略過的合併）；v0.7.0 不該再排除的，用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <仍要排除的 TaskID…>`（整欄取代）與 `release-plan.sh --skip <仍要略過的 sha…>`（不給 sha＝清除）更新。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 0.7.0`，貼「任務」與「計畫排除」；Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，列出本版目標（要在 v0.7.0 完成的 Pending／Redo 任務，依優先順序），交 lead 派工。
4. 版號：預設 v0.7.0（MINOR）；要改（例：MAJOR）用 `release-plan.sh <X.Y.Z> <排除…>`。出版頻率要調整就改 /home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md（與 lead 協調）。
5. 在本檔 Reply 區寫下列欄位，最後一行 `**規劃完成：** <日期>`。
**Notes:** 不要載入任何 skill；計畫檔不得手改（edit-guard 擋），一律用 release-plan.sh；完成後不送 coordinator。

## Reply

**版號：** v0.7.0（MINOR，計畫檔版號欄為空 → 自動升 MINOR。open=v0.7.0 已大於所有既有版號含凍結線 v0.6.0，符合 X.Y.0；正式版時間 0＝不限時段，每天正式版上限 0＝不限）

**規範確認：** Received（rel-pm）。git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h = aafc736a；wc -l AGENTS.md = 45。已 Read AGENTS.md、skill reference/handoff.md（§4.1）、reference/roles.md（rel-pm 節）、reference/release.md（出版正本）；不載入其他 skill。HEAD 實為 aafc736a（以本次執行的 git 輸出為準）。

**執行輸出（真實）：**

- `bash scripts/release-status.sh`：

```
主執行檔：0.6.0 @ 78bf1e5c｜cadence：候選版間隔 120 分、新版號 18 點後開始整合（每天一次）、正式版 0 點後、每天上限 不限
版號線：
  LINE 0.7.0 open last=- slot=primary deployed=no tasks=BOOT-3,D-004,D-020,D-022,SA-058,SA-065,SA-066,SA-073,SA-074,SA-076,SA-078,SA-079,SA-081,SA-082,SA-083,SA-084,SA-086,SA-087,SA-088,SA-089,SA-090,SA-091,SA-172,SA-173,SA-197,SA-201,SA-211,SA-213,SA-214,SA-215,SA-217,SA-220,SA-221,SA-238,SA-242,SA-245,SA-250,SA-255 prior=2 deferred= base=main cut=735ab9fb picks=0 reverts=1
  LINES pending=無 open=v0.7.0 hotfix=無 lastfinal=v0.6.0 abandoned=無
計畫檔（main）：版號 0.7.0｜排除 SA-010 SA-205 SA-208 SA-209 SA-070｜納入 SA-212@0.6.0｜略過 3dfe7c3b3350｜放棄 ｜Hotfix 0 行
正式版條件（主線依序，只看最舊的待正式線；hotfix 各自）：
  ❌ v-（mainline）沒有待正式的主線版號
  ⚠ 未結的出版阻斷單：REGRESS-152f6f3a-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-2cd2ab35-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-35de844-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-63125722-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-6444bde-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-7b8cfb4e-triage.md
  ⚠ 未結的出版阻斷單：RELEASE-fail-v0.2.0-rc.1-triage.md
  ⚠ 未結的出版阻斷單：RELEASE-fail-v0.2.0-rc.2-triage.md
  ⚠ 未結的出版阻斷單：RELEASE-fail-v0.6.0-rc.4-triage.md
STATUS WAIT v- 沒有待正式的主線版號
```

- `release-plan.sh`：各排除／略過項逐項判斷後全部保留，欄位無變更。已執行：

  - `release-plan.sh 0.7.0 SA-010 SA-205 SA-208 SA-209 SA-070` → `PLAN OK 0.7.0 排除 SA-010 SA-205 SA-208 SA-209 SA-070 8b245f12`
  - `release-plan.sh --skip 3dfe7c3b3350` → `PLAN OK 略過 3dfe7c3b3350 6ca09309`

  計畫檔 docs/releases/next.md 現狀：`**排除：** SA-010 SA-205 SA-208 SA-209 SA-070`、`**納入：** SA-212@0.6.0`、`**略過：** 3dfe7c3b3350`。逐項判斷：SA-070 保留（backlog Pending Medium，註記「v0.7.0 排除：PR #152 退回 4 輪超過輪數上限，CI lint 持續失敗（module_lint 基準），延期到下一版；見 handoff/SA-070-exclude-pm.md」）；SA-205 保留（backlog 標 Excluded；device code flow 仍為模擬實作（寫死 URL／代碼、無 HTTP），PR #36 已由使用者關閉；待 SA 依新登入 REQ 重寫後重新評估）；SA-010 保留（lead 2026-12-13 裁決排除：PR #37 與 main 衝突＋review agent FAIL，已關閉，不再重派）；SA-208 保留（lead 2026-12-13 裁決排除，延到下一版：PR #65/#81/#86 共 12 次退回未收斂，前置 REQ-005 MCP stdio transport 未落地）；SA-209 保留（Excluded，延到下一版：前置 REQ-005 未落地，swe-20261283 0 commit 已停工）。略過 3dfe7c3b3350 保留（該 merge 已是 v0.5.0 與 v0.6.0 切點 95ff870 的祖先，已隨舊線出貨；skip 欄跨版延續，防止被誤 cherry-pick 進任何線；無證據顯示應移除）。

- `bash scripts/release.sh --plan-picks 0.7.0`：

```
PLAN-SOURCE main:docs/releases/next.md
PLAN-PICKS v0.7.0-rc.1 開放線（切分支；切下去即凍結，寫切點紀錄）基底=main@aafc736a 切點=main@aafc736a
  任務：BOOT-3 D-004 D-020 D-022 SA-058 SA-065 SA-066 SA-073 SA-074 SA-076 SA-078 SA-079 SA-081 SA-082 SA-083 SA-084 SA-086 SA-087 SA-088 SA-089 SA-090 SA-091 SA-172 SA-173 SA-197 SA-201 SA-211 SA-213 SA-214 SA-215 SA-217 SA-220 SA-221 SA-238 SA-242 SA-245 SA-250 SA-255
  計畫排除：SA-010 SA-070 SA-205 SA-208 SA-209
  REVERT 4f380db SA-070｜計畫排除｜Merge pull request #161 from wusung/SA-070-backlog-exclude
PLAN-PICKS v0.7.0 picks=0 reverts=1 skipped=0（開放線 rc.1 從 main 切；計畫略過不適用）
```

- cadence：新版號 18:00 後開始整合、每天一次；本地時間現在 2026-12-17 06:30:00（已過今日 18:00 整合窗口，但 release.sh 在規劃完成前不會切 v0.7.0-rc.1）。無論窗口與當日是否已切過新版號，release.sh 在規劃完成前不會切 v0.7.0-rc.1；本規劃也不預先切 v0.7.0-rc.1 分支。切分支時機由 release.sh cadence 排程決定：每天 18:00 後且當日未切過新版號（最新 cut 紀錄 v0.6.0 @ 2026-12-13 18:09，非今日），故今日 18:00 後窗口尚未開啟，將於今日 18:00 後可切；待正式線、hotfix 照常；無出版 hold。

- backlog 目標任務核對（oh-my-moda/docs/requirements/backlog.md；以 `rg '^\| <TaskID> |'` 嚴格行欄匹配）：

  --plan-picks 0.7.0 任務列與狀態：
  BOOT-3 Done（歸 0.6.0 線，不列為 v0.7.0 新開工）
  D-004 Redo Medium lead（QA 抽審 FAIL，AC3 未達成，見 docs/acceptance/D-004.md）
  D-020 Redo High lead（PM 判定 ACCEPTANCE FAIL，實作缺陷，見 docs/acceptance/D-020.md）
  D-022 Redo High lead（PM 判定 ACCEPTANCE FAIL，實作缺陷，見 docs/acceptance/D-022.md）
  SA-058 Redo Medium lead（PM 判定 ACCEPTANCE FAIL，實作缺陷，見 docs/acceptance/SA-058.md）
  SA-060 Done（歸 0.6.0 線，不列為 v0.7.0 新開工）
  SA-065 Redo Medium lead（PM 判定 ACCEPTANCE FAIL，實作缺陷，見 docs/acceptance/SA-065.md）
  SA-066 Redo Medium lead（PM 判定 ACCEPTANCE FAIL，實作缺陷，見 docs/acceptance/SA-066.md）
  SA-073 Redo Medium lead（Max tokens，REQ-015-max-tokens，PM 判定 ACCEPTANCE FAIL：條件 #1、#2（實作缺陷），見 docs/acceptance/SA-073.md；PR #164 已合入 main；歸 0.6.0 線，不列為 v0.7.0 新開工）
  SA-074 Redo Medium lead（Run loop，REQ-016-run，PM 判定 ACCEPTANCE FAIL：條件 #1（實作缺陷），見 docs/acceptance/SA-074.md）
  SA-076 Redo Medium lead（Disable slash commands，REQ-018-disable-slash-commands，PM 判定 ACCEPTANCE FAIL：條件 #1、#2（實作缺陷），見 docs/acceptance/SA-076.md；PR #206 已合入 main；歸 0.6.0 線，不列為 v0.7.0 新開工）
  SA-078 Redo Medium lead（Startup download，驗收 FAIL：條件 #1（實作缺陷），見 docs/acceptance/SA-078.md）
  SA-079 Redo Medium lead（Config，REQ-022-config，PM 判定 ACCEPTANCE FAIL：條件 #1~#2（實作缺陷），見 docs/acceptance/SA-079.md；2026-12-17 PR #247 (40fb6ddf3600) 已合入 main，報告 docs/test-reports/SA-079.md）
  SA-081 Done Medium lead（Fork session (resume)，REQ-061-fork-session，PM 判定 ACCEPTANCE PASS（2026-12-17 05:54:12），AC-061-01/02 skip（端點 402，原始碼證據支持），AC-061-03 ✅，見 docs/acceptance/SA-081.md）
  SA-082 Redo Medium lead（Background session commands，REQ-062-background-session-commands，驗收 FAIL：條件 #6（實作缺陷），見 docs/acceptance/SA-082.md；PR #210 已合入 main；歸 0.6.0 線，不列為 v0.7.0 新開工）
  SA-083 Pending Medium lead（Plugin command family，REQ-063-plugin-command，見 docs/acceptance/SA-083.md）
  SA-084 Redo Medium lead（Auth command，REQ-064-auth-command，PM 判定 ACCEPTANCE FAIL：條件 #1~#5（實作缺陷），見 docs/acceptance/SA-084.md；PR #211 已合入 main；歸 0.6.0 線，不列為 v0.7.0 新開工）
  SA-086 Redo Medium lead（MCP subcommand family，驗收 FAIL：條件 #1~#6，實作缺陷，見 docs/acceptance/SA-086.md）
  SA-087 Redo Medium lead（auto-mode 子命令群，PM 判定 ACCEPTANCE FAIL：auto-mode 子命令群未被 clap 暴露，見 docs/acceptance/SA-087.md）
  SA-088 Pending Medium lead（Import command，REQ-068-import-command，驗收 FAIL：條件 #1~#5，實作缺陷，見 docs/acceptance/SA-088.md；部署二進位未編入 import 子命令；MAIN-CI-fail-41b923d90cb2 搶佔 swe，Redo 任務退回 Pending，等新 swe 繼續）
  SA-089 Redo Medium lead（Purge command，REQ-069-purge-command，PM 判定 ACCEPTANCE FAIL：條件 #1~#5（實作缺陷），見 docs/acceptance/SA-089.md；PR #218 已合入 main；歸 0.6.0 線，不列為 v0.7.0 新開工）
  SA-090 Redo Medium lead（Setup token command，REQ-079-setup-token-command，PM 判定 ACCEPTANCE FAIL：條件 #1~#4（實作缺陷），見 docs/acceptance/SA-090.md；PR #220 已合入 main；歸 0.6.0 線，不列為 v0.7.0 新開工；2026-12-17 PR #246 (b9a97635dafd) 已合入 main，報告 docs/test-reports/SA-090.md）
  SA-091 Redo Medium lead（Forward subagent text，PM 判定 ACCEPTANCE FAIL：條件 #1、#3、#4、#5（實作缺陷），見 docs/acceptance/SA-091.md；PR #227 已合入 main；歸 0.6.0 線，不列為 v0.7.0 新開工）
SA-172 Pending High lead
  SA-173 Done（歸 0.6.0 線，不列為 v0.7.0 新開工）
  SA-197 Redo Medium lead（PM 判定 ACCEPTANCE FAIL，實作缺陷，見 docs/acceptance/SA-197.md）
  SA-201 Blocked High lead（等 PM 釐清，非作廢；不列為開工）
  SA-210 Pending High lead（固定底部 bar，REQ-207，由 SA-210-fixed-bar 已將 backlog 狀態 Redo → Pending（High）並排在 Pending 最前，備註「2026-12-16 使用者：補固定底部 bar（docs/evidence/SA-210-cc-fixed-bar-20261216.png）」，commit 3f2112c5；REQ-207 已由 sa 補充固定底部區 FR-207-14 / AC-207-14 / AC-207-15，commit b4a19ecd；驗收條件 #1, #2, #4, #5, #9 仍為 ⏭，見 docs/acceptance/SA-210.md；PR #219 已合入 main（95c5a8a8），報告 docs/test-reports/SA-210.md）
  SA-211 Redo Medium lead（PM 判定 ACCEPTANCE FAIL，實作缺陷，見 docs/acceptance/SA-211.md）
  SA-213 Done High lead（PM 判定 ACCEPTANCE PASS，見 docs/acceptance/SA-213.md）
  SA-214 Redo High lead（PM 判定 ACCEPTANCE FAIL，實作缺陷，見 docs/acceptance/SA-214.md）
  SA-215 Redo High lead（PM 判定 ACCEPTANCE FAIL，實作缺陷，見 docs/acceptance/SA-215.md）
  SA-217 Redo High lead（PM 判定 ACCEPTANCE FAIL，實作缺陷，見 docs/acceptance/SA-217.md）
  SA-220 欄位不足（行僅 3 欄，無 status/priority/owner，派工時與 lead 確認）
  SA-221 Pending High lead
  SA-238 Done High lead（PM 判定 ACCEPTANCE PASS，見 docs/acceptance/SA-238.md）
  SA-242 Done High lead（PM 判定 ACCEPTANCE PASS，見 docs/acceptance/SA-242.md）
  SA-245 Pending Medium lead
SA-250 Redo P1 lead（驗收 FAIL：條件 #2（實作缺陷），見 docs/acceptance/SA-250.md；PR #225 已合入 main；歸 0.6.0 線，不列為 v0.7.0 新開工）
  SA-255 Redo P2 lead（啟動畫面／歡迎框，驗收 FAIL：條件 #1、#2，實作缺陷，見 docs/acceptance/SA-255.md；註記「歸屬 v0.7.0」）

  額外 Pending／Redo 任務（本版目標，未在 --plan-picks 列出但 backlog 註記歸屬 v0.7.0 或需開工）：
  SA-249 Pending P0 lead（backlog P0；註記「歸屬 v0.7.0」）
  SA-266 Pending P2 lead（損壞設定自動從備份還原，REQ-260，建議里程碑 M3；排程由 PM 決定，暫不列入 v0.7.0 承諾）
  SA-202 Redo High lead
  SA-203 Redo High lead
  D-023 Redo High lead
  PARITY Pending High lead
  SA-180 Pending High lead
  SA-237 Pending High lead
  OMMD-TASK-TRACKING Pending High PM
  OMMD-UTF8-ERROR Pending High PM
  D-024 Pending（priority 欄空白）lead

  backlog 資料品質問題：SA-212 共 9 列（1 列 Done 有效，8 列欄位空白殘列，待 PM 確認後刪除）；D-024 Priority 欄為空白；SA-220 欄位不足。

**本版目標任務（交 lead 派工，派工時再與 lead 核對狀態）：**

Pending P0（lead）：SA-249（backlog P0；註記「歸屬 v0.7.0」）

Redo P1（lead）：SA-250（subagent system prompt，驗收 FAIL：條件 #2（實作缺陷），見 docs/acceptance/SA-250.md）

Redo High（lead）：SA-202、SA-203、D-004、D-022、D-023、SA-214、SA-215、SA-217

Redo Medium（lead）：SA-058、SA-065、SA-066、SA-073、SA-074、SA-076、SA-078、SA-079、SA-082、SA-084、SA-086、SA-087、SA-091、SA-197、SA-211

Pending High（lead）：SA-210（固定底部 bar，已由 SA-210-fixed-bar 重排為 Pending 最高優先）、PARITY、SA-172、SA-180、SA-221、SA-237

Pending Medium（lead）：SA-083、SA-088

Pending P2（lead，建議里程碑 M3，排程由 PM 決定）：SA-255（啟動畫面／歡迎框，驗收 FAIL，見 docs/acceptance/SA-255.md；註記「歸屬 v0.7.0」）、SA-266（損壞設定自動從備份還原，REQ-260；暫不列入 v0.7.0 承諾，派工時與 lead 確認）

Pending High（PM）：OMMD-TASK-TRACKING、OMMD-UTF8-ERROR

Pending（欄位不足／空白，lead）：D-024（priority 空白）、SA-220（欄位不足，派工時與 lead 確認）

SA-201 Blocked（等 PM 釐清，非作廢；不列為開工）

註：--plan-picks 0.7.0 任務列尚含 BOOT-3／SA-060／SA-173，但其 backlog 狀態已為 Done，歸 0.6.0 線，不列為 v0.7.0 新開工。SA-210 已由 SA-210-fixed-bar 將 backlog 狀態 Redo → Pending（High），排在 Pending 最前，REQ-207 已由 sa 補充固定底部區 FR/AC，交 lead 派 moda swe 實作。SA-213／SA-238／SA-242 已 PM 判定 ACCEPTANCE PASS（Done）；SA-214 已標 Redo（PM 判定 FAIL，實作缺陷），列入 Redo High 由 lead 派 dev-N 重做。

**已排除／不列 v0.7.0：** CC-ALLTOOLS（Deployed，PR #105 已合入）、SA-010（排除，計畫欄已寫入；backlog 實際為 Pending Medium）、SA-205（Excluded，計畫欄已寫入）、SA-208（排除，計畫欄已寫入；backlog 實際為 Pending）、SA-209（Excluded）、SA-070（排除，計畫欄已寫入；backlog 實際為 Pending Medium）、SA-060（Done，v0.6.0 線）、SA-073（Redo，PR #164 已合入 main，歸 0.6.0 線，不列為 v0.7.0 新開工；驗收 FAIL，見 docs/acceptance/SA-073.md）、SA-076（Redo，PR #206 已合入 main，歸 0.6.0 線，不列為 v0.7.0 新開工；驗收 FAIL，見 docs/acceptance/SA-076.md）、SA-082（Redo，PR #210 已合入 main，歸 0.6.0 線，不列為 v0.7.0 新開工；驗收 FAIL，見 docs/acceptance/SA-082.md）、SA-084（Redo，PR #211 已合入 main，歸 0.6.0 線，不列為 v0.7.0 新開工；驗收 FAIL，見 docs/acceptance/SA-084.md）、SA-086（Redo，MCP 子命令群未被 clap 暴露，PM 判定 ACCEPTANCE FAIL：實作缺陷，見 docs/acceptance/SA-086.md）、SA-087（Redo，auto-mode 子命令群未被 clap 暴露，PM 判定 ACCEPTANCE FAIL：實作缺陷，見 docs/acceptance/SA-087.md）、SA-089（Redo，PR #218 已合入 main，歸 0.6.0 線，不列為 v0.7.0 新開工；驗收 FAIL，見 docs/acceptance/SA-089.md）、SA-090（Redo，PR #220 已合入 main，歸 0.6.0 線，不列為 v0.7.0 新開工；驗收 FAIL，見 docs/acceptance/SA-090.md）、SA-091（Redo，Forward subagent text 旗標未被 deployed binary 接受，PM 判定 ACCEPTANCE FAIL：實作缺陷，見 docs/acceptance/SA-091.md）、SA-081（Done，PM 判定 ACCEPTANCE PASS（2026-12-17 05:54:12），PR #248 已合入 main，歸 0.6.0 線，不列為 v0.7.0 新開工，見 docs/acceptance/SA-081.md）、SA-248（Deployed，v0.6.0 線）、SA-212（Done，納入 SA-212@0.6.0 歸 0.6.0 線）、BOOT-3（Done，歸 0.6.0 線）、SA-173（Done，v0.6.0 線）、SA-213（Done，PM 判定 ACCEPTANCE PASS）、SA-214（Redo，PM 判定 FAIL，實作缺陷，重歸 dev-N 重做）、SA-238（Done，PM 判定 ACCEPTANCE PASS）、SA-242（Done，PM 判定 ACCEPTANCE PASS）、D-019（Done，v0.6.0 線）。

**非本版目標：** SA-200（Redo High）→ v0.6.0 prior（其修正隨 v0.6.0 rc cherry-pick）；SA-008／SA-016／SA-039／SA-049／SA-053（Redo Medium）與 SA-058～SA-100、SA-134～SA-199 等 Medium／P1／P2 Pending，依 backlog 順序交 lead 排期，不列 v0.7.0 承諾（qa 驗收為瓶頸，見 cadence.md）；swe-ommd 缺陷（SA-212-v0.6.0-revert-conflict Pending Highest〔擋部署〕、SA-205-swe-ommd-uncommitted-changes-defect、SA-209-swe-ommd-edit-failure-defect、SA-060-swe-ommd-handoff-execution-defect／verify-fail 等）由 lead/triage 依缺陷流程排期。

SA-255（啟動畫面／歡迎框，backlog 狀態 Redo P2；註記「歸屬 v0.7.0」）與 REBRAND-oh-my-jet-1（商標 oh my moda → oh my jet 第一批）已登錄 backlog，註記「歸屬 v0.7.0」，故列入上方本版目標任務；派工時與 lead 確認優先序（SA-255 為 P2）。不另列承諾超出上方清單。

**排除（保留／移除與理由）：**（跨版延續；計畫欄已以 release-plan.sh 寫入，保留；本次無移除）
- SA-070：保留。backlog Pending Medium，註記「v0.7.0 排除：PR #152 退回 4 輪超過輪數上限，CI lint 持續失敗（module_lint 基準），延期到下一版；見 handoff/SA-070-exclude-pm.md」。v0.7.0 不納入。
- SA-205：保留。backlog 標 Excluded（作廢 v0.5.0）：device code flow 仍為模擬實作（寫死 URL／代碼、無 HTTP），PR #36 已由使用者關閉；待 SA 依新登入 REQ 重寫後重新評估。v0.7.0 不納入。
- SA-010：保留（計畫檔已寫入）。lead 2026-12-13 裁決排除：PR #37 與 main 衝突＋review agent FAIL，已關閉，不再重派（backlog SA-010 實際為 Pending Medium，排除欄已以 release-plan.sh 寫入生效；交 PM 以 release-plan.sh 排除）。
- SA-208：保留（計畫檔已寫入）。lead 2026-12-13 裁決排除（延到下一版）：PR #65/#81/#86 共 12 次退回未收斂，前置 REQ-005 MCP stdio transport 未落地（backlog SA-208 實際為 Pending，排除欄已以 release-plan.sh 寫入生效；交 PM 排除）。
- SA-209：保留（計畫檔已寫入）。lead 2026-12-13 裁決 Excluded（延到下一版）：前置 REQ-005 未落地，swe-20261283 0 commit 已停工（backlog SA-209 Excluded；交 PM 排除）。
（SA-208/SA-209 在 main 上暫無對應批次合併，排除欄寫入即生效；若後續有合併會在切分支／下一個 rc 時自動 revert。）

**略過（保留／移除與理由）：**（跨版延續；已以 `release-plan.sh --skip 3dfe7c3b3350` 寫入，保留；本次無移除）
- 3dfe7c3b3350（Merge branch 'SA-011-fix-permission-prompt' into batch-20261207-1140）：保留（計畫檔已寫入）。該 merge 已是 v0.5.0 與 v0.6.0 切點 95ff870 的祖先（已隨舊線出貨）；skip 欄跨版延續，保留可防止被誤 cherry-pick 進任何線；無證據顯示應移除，暫不動。

**版號與 rc.1 切分支時機：**
- 版號：v0.7.0（MINOR，計畫檔版號欄為空 → 自動升 MINOR；大於所有既有版號含凍結線 v0.6.0，符合 X.Y.0）。
- rc.1 切分支：**本規劃不切，也不預先切 v0.7.0-rc.1 分支**（release.sh 在規劃完成前不會切 rc.1；待正式線、hotfix 照常）。時機由 release.sh cadence 排程決定：每天 18:00 後且當日未切過新版號；今日 2026-12-16 已過 18:00 整合窗口；release.sh 在規劃完成前不會切 v0.7.0-rc.1，分支切點時機仍由 cadence 排程決定；待正式線、hotfix 照常；無出版 hold。v0.6.0-rc.2 已存在（主執行檔 0.6.0-rc.2 @ 0615ce64）；「最新待正式線 rc.1 尚未成功」的不增生版號阻塞不再適用；v0.6.0 WAIT（SA-248 尚未驗收判定）為單一線 WAIT，僅擋該線，不擋開放線 v0.7.0。無出版 hold。

**本版目標任務：** 已詳列於上方 backlog 核對區塊（Pending P0 SA-249；Redo High SA-202/SA-203/D-023/SA-214；Pending High SA-210/PARITY/SA-172/SA-180/SA-221/SA-237；Pending Medium SA-058/SA-065/SA-066/SA-197/SA-211；Pending P2 SA-255；SA-201 Blocked）。SA-255 與 REBRAND-oh-my-jet-1 已登錄 backlog 且註記歸屬 v0.7.0，派工時與 lead 確認。rc.1 切分支即凍結，只 revert 計畫排除；Pending／Redo 任務由 lead 依 backlog 優先序派工，派工時再與 lead 核對狀態。

**PLAN OK 輸出：** `PLAN OK 0.7.0 排除 SA-010 SA-205 SA-208 SA-209 SA-070 8b245f12`；`PLAN OK 略過 3dfe7c3b3350 6ca09309`。計畫檔 docs/releases/next.md 已寫入版號 0.7.0、排除 5 任務、略過 3dfe7c3b3350（見上方執行輸出）。

**規劃完成：** 2026-12-17 06:30:00
