**Task ID:** RELEASE-PLAN-v0.7.0
**From:** 推進器（規則 1e，2026-12-13 18:09:50）
**To:** rel-pm（出版專用臨時 tab，推進器以 scripts/py/rel_start.py 開；用完即關）
**Background:** 上一條線已切 rc（第一次切 rc 即凍結，不論 rc.1 成不成功；最新 rc tag：凍結線 v0.6.0（切點 95ff870，rc.1 尚未成功；最新 rc tag v0.5.0-rc.3）），功能凍結；之後合入 main 的新任務歸開放線 **v0.7.0**。使用者：「版本有 rc 的時候，就可以規劃新版本了」。規則正本：/home/ubuntu/Workspace/oh-my-moda/skill reference/release.md 原 Git Worktree §6；計畫指令見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-procedure-pm.md。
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
**版號：** v0.7.0（MINOR，預設自動；計畫檔版號欄為空 → 自動升 MINOR。open=v0.7.0 已大於所有既有版號含凍結線 v0.6.0，符合 X.Y.0；正式版時間 0＝不限時段，每天正式版上限 0＝不限）

**規範確認：** Received（rel-pm）。git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h = f7804458；wc -l AGENTS.md = 45。已 Read AGENTS.md、skill reference/handoff.md（§4.1）、reference/roles.md（rel-pm 節）、reference/release.md（出版正本）；不載入其他 skill。

**執行輸出（真實）：**
- `bash scripts/release-status.sh`：
```
主執行檔：0.6.0-rc.1 @ 95ff870c｜cadence：候選版間隔 120 分、新版號 18 點後開始整合（每天一次）、正式版 0 點後、每天上限 不限
版號線：
  LINE 0.6.0 mainline last=v0.6.0-rc.1 slot=primary deployed=primary tasks=D-019,SA-206,SA-212,SA-248 prior=3 deferred=SA-060 base=v0.6.0-rc.1 cut=95ff870 picks=0 reverts=0 rc1=ok
  LINE 0.7.0 open last=- slot=primary deployed=no tasks=SA-060 prior=7 deferred= base=main cut=f7804458 picks=0 reverts=0
  LINES pending=0.6.0 open=v0.7.0 hotfix=無 lastfinal=v0.5.0 abandoned=無
計畫檔（main）：版號 ｜排除 SA-010 SA-205 SA-208 SA-209｜納入 SA-212@0.6.0｜略過 3dfe7c3b3350｜放棄 ｜Hotfix 0 行
正式版條件（主線依序，只看最舊的待正式線；hotfix 各自）：
  ❌ v0.6.0（mainline）v0.6.0 任務尚未驗收判定：D-019 SA-248
      D-019 Deployed（無驗收檔）
      SA-206 Done（ACCEPTANCE PASS）
      SA-212 Done（ACCEPTANCE PASS）
      SA-248 Deployed（無驗收檔）
  ⚠ 未結的出版阻斷單：REGRESS-152f6f3a-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-2cd2ab35-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-35de844-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-63125722-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-6444bde-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-7b8cfb4e-triage.md
  ⚠ 未結的出版阻斷單：RELEASE-fail-v0.2.0-rc.1-triage.md
  ⚠ 未結的出版阻斷單：RELEASE-fail-v0.2.0-rc.2-triage.md
STATUS WAIT v0.6.0 v0.6.0 任務尚未驗收判定：D-019 SA-248
```
  註：tags 現有 v0.6.0-rc.1（rc1=ok，主執行檔 0.6.0-rc.1 @ 95ff870c），與舊規劃單預設「rc.1 尚未成功」不符，以腳本輸出為準；v0.6.0 WAIT（D-019 SA-248 尚未驗收判定）為單一線 WAIT，僅擋該線（release.md 候選版 §4），不阻開放線 v0.7.0，故 v0.7.0 開放線可規劃。
- `bash scripts/release-plan.sh --skip 3dfe7c3b3350`：
```
release.sh --dry-check：RELEASE SKIP v0.6.0 沒有新的相關變動；v0.7.0 開放線等 PM 規劃下一版（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.7.0-pm.md Reply 區 **規劃完成：**）；
PLAN OK 略過 3dfe7c3b3350 10314163
```
  略過欄已修正：移除 b60262ba4adf（SA-212 合併，已納入 0.6.0 線，不應同時列在 略過），僅保留 3dfe7c3b3350（SA-011 batch 合併，已是 0.5.0/0.6.0 切點祖先，已隨舊線出貨，跨版延續保留防止誤 cherry-pick）。

- `bash scripts/release.sh --plan-picks 0.7.0`：
```
PLAN-SOURCE main:docs/releases/next.md
PLAN-PICKS v0.7.0-rc.1 開放線（切分支；切下去即凍結，寫切點紀錄）基底=main@f7804458 切點=main@f7804458
  任務：SA-060
  計畫排除：SA-010 SA-205 SA-208 SA-209
PLAN-PICKS v0.7.0 picks=0 reverts=0 skipped=0（開放線 rc.1 從 main 切；計畫略過不適用）
```
- cadence（2026-12-14 03:21 CST）：新版號 18:00 後才開始整合、每天一次；今日（2026-12-14）尚未切過新版號（最新 cut 紀錄 v0.6.0 @ 2026-12-13 18:09，~/.local/state/oh-my-moda/release/cut/），故 v0.7.0 **今日不切 rc.1**，待 18:00 後窗口。

- backlog 目標任務核對（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md；根 docs/requirements/ 僅含 README.md，此 backlog 才是正本）：
  - Redo High（lead）：SA-202、SA-203、D-023
  - Pending High（lead）：SA-201 **Blocked**（2026-12-14 lead 裁決：AC-201-06 需求待釐清、AC-201-10 pty 整合測試未補，等 PM 釐清，非作廢；規劃單原寫 Pending，以 backlog 為準）、PARITY、SA-172、SA-173、SA-180、D-020、D-022、SA-196、SA-213、SA-214、SA-215、SA-217、SA-221、SA-237、SA-238、D-025～D-029
  - Pending Medium（lead）：SA-245（backlog 同 ID 另見 High 行，派工時與 lead 確認）
  - Pending P0（lead）：SA-249
  - Pending High（PM）：OMMD-TASK-TRACKING、OMMD-UTF8-ERROR
  - 已排除／不列 v0.7.0：CC-ALLTOOLS（Deployed，PR #105 已合入）、SA-205（Excluded）、SA-208（排除，計畫欄已寫入；backlog 實際為 Pending）、SA-209（Excluded）、SA-010（排除，計畫欄已寫入；backlog 實際為 Pending）、SA-060（Deployed，v0.6.0 線）、SA-248（Pending P0，v0.6.0 線）。

  交 lead 派工，派工時再與 lead 核對狀態。
  非本版目標：SA-200／SA-210（Redo High）→ v0.6.0 prior（其修正隨 v0.6.0 rc cherry-pick）；SA-008／SA-016／SA-039／SA-049／SA-053（Redo Medium）與 SA-058～SA-100、SA-134～SA-199 等 Medium／P1／P2 Pending，依 backlog 順序交 lead 排期，不列 v0.7.0 承諾（qa 驗收為瓶頸，見 cadence.md）；swe-ommd 缺陷（SA-212-v0.6.0-revert-conflict Pending Highest〔擋部署〕、SA-205-swe-ommd-uncommitted-changes-defect、SA-209-swe-ommd-edit-failure-defect、SA-060-swe-ommd-handoff-execution-defect／verify-fail 等）由 lead/triage 依缺陷流程排期。

**排除（保留／移除與理由）：**（跨版延續；計畫欄已以 release-plan.sh 寫入，保留；本次無移除）
- SA-205：保留。backlog 標 Excluded（作廢 v0.5.0）：device code flow 仍為模擬實作（寫死 URL／代碼、無 HTTP），PR #36 已由使用者關閉；待 SA 依新登入 REQ 重寫後重新評估。v0.7.0 不納入。
- SA-010：保留（計畫檔已寫入）。lead 2026-12-13 裁決排除：PR #37 與 main 衝突＋review agent FAIL，已關閉，不再重派（backlog SA-010 實際為 Pending，排除欄已以 release-plan.sh 寫入生效；交 PM 以 release-plan.sh 排除）。
- SA-208：保留（計畫檔已寫入）。lead 2026-12-13 裁決排除（延到下一版）：PR #65/#81/#86 共 12 次退回未收斂，前置 REQ-005 MCP stdio transport 未落地（backlog SA-208 實際為 Pending，排除欄已以 release-plan.sh 寫入生效；交 PM 排除）。
- SA-209：保留（計畫檔已寫入）。lead 2026-12-13 裁決 Excluded（延到下一版）：前置 REQ-005 未落地，swe-20261283 0 commit 已停工（backlog SA-209 Excluded；交 PM 排除）。
（SA-208/SA-209 在 main 上暫無對應批次合併，排除欄寫入即生效；若後續有合併會在切分支／下一個 rc 時自動 revert。）

**略過（保留／移除與理由）：**（跨版延續；已以 `release-plan.sh --skip 3dfe7c3b3350` 寫入，PLAN OK：10314163）
- 3dfe7c3b3350（Merge branch 'SA-011-fix-permission-prompt' into batch-20261207-1140）：保留（計畫檔已寫入）。該 merge 已是 v0.5.0 與 v0.6.0 切點 95ff870 的祖先（已隨舊線出貨）；skip 欄跨版延續，保留可防止被誤 cherry-pick 進任何線；無證據顯示應移除，暫不動。
- b60262ba4adf（Merge pull request #73 from wusung/SA-212-swe-20261246）：已移出 略過 欄。該 merge 已納入 0.6.0 線（納入 b60262ba4adf@0.6.0），同時列在 略過 會互相矛盾（納入＝歸線，略過＝全線不 cherry-pick），故以 release-plan.sh --skip 僅保留 3dfe7c3b3350。

**版號與 rc.1 切分支時機：**
- 版號：v0.7.0（MINOR，計畫檔未寫 版號，自動升 MINOR；大於所有既有版號含凍結線 v0.6.0，符合 X.Y.0）。
- rc.1 切分支：**本規劃不切，也不預先切 v0.7.0-rc.1 分支**（release.sh 在規劃完成前不會切 rc.1；待正式線、hotfix 照常）。時機由 release.sh cadence 排程決定：每天 18:00 後且當日未切過新版號；今日 2026-12-14 尚未切過，最早於 2026-12-14 18:00 後窗口切。v0.6.0-rc.1 tag 已存在（rc1=ok），「最新待正式線 rc.1 尚未成功」的不增生版號阻塞不再適用；v0.6.0 WAIT（D-019 SA-248 尚未驗收判定）為單一線 WAIT，僅擋該線，不擋開放線 v0.7.0。無出版 hold。

**本版目標任務：** v0.7.0 開放線目前無未歸屬的新任務合併（main 自切點 95ff870 之後僅有 handoff 自動提交），rc.1 切分支即凍結，只 revert 計畫排除；Pending／Redo 任務由 lead 依 backlog 優先序派工；v0.7.0 目標（High／P0 優先）：SA-202（Redo High）、SA-203（Redo High）、D-023（Redo High）、SA-201（Pending High，等 PM 釐清，非作廢；backlog 實際為 Blocked）、PARITY（Pending High）、SA-172、SA-173、SA-180、SA-196、SA-213、SA-214、SA-215、SA-217、SA-221、SA-237、SA-238（Pending High）、OMMD-TASK-TRACKING、OMMD-UTF8-ERROR（Pending High）、D-020、D-022、D-025～D-029（Pending High）、SA-245（Pending Medium）、SA-249（Pending P0）；新增：SA-255（Pending P2，啟動畫面／歡迎框，可與 REBRAND-oh-my-jet-1 合併）、REBRAND-oh-my-jet-1（Pending High，商標 oh my moda → oh my jet 第一批，使用者可見商標）。交 lead 派工，派工時再與 lead 核對狀態。

**PLAN OK 輸出：** 本次無排除／略過欄位變更，未重複執行 release-plan.sh，故無新 PLAN OK。既執行：`PLAN OK 略過 3dfe7c3b3350 10314163`（計畫檔 docs/releases/next.md 略過欄已為僅 3dfe7c3b3350，見上方執行輸出）。

**規劃完成：2026-12-14**
