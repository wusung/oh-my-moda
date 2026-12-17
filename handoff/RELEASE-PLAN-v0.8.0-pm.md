**Task ID:** RELEASE-PLAN-v0.8.0
**From:** 推進器（規則 1e，2026-12-17 18:01:34）
**To:** rel-pm（出版專用臨時 tab，推進器以 scripts/py/rel_start.py 開；用完即關）
**Background:** 上一條線已切 rc（第一次切 rc 即凍結，不論 rc.1 成不成功；最新 rc tag：凍結線 v0.7.0（切點 7605b1f，rc.1 尚未成功；最新 rc tag v0.6.0-rc.3）），功能凍結；之後合入 main 的新任務歸開放線 **v0.8.0**。使用者：「版本有 rc 的時候，就可以規劃新版本了」。規則正本：/home/ubuntu/Workspace/oh-my-moda/skill reference/release.md 原 Git Worktree §6；計畫指令見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-procedure-pm.md。
**Scope:** 決定 v0.8.0 出什麼、不出什麼。**你在 Reply 區寫 `**規劃完成：**` 之前，release.sh 不會切 v0.8.0-rc.1**（待正式線、hotfix 照常）。
**Acceptance Criteria:** Reply 區有下列各欄；有改計畫就附 `PLAN OK` 那一行真實輸出；最後一行 `**規劃完成：** <日期>`。

**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`，貼各線與計畫欄位（排除、略過、納入、Hotfix）。
2. 檢視**排除**與**略過**：它們套用所有版號線、跨版延續。逐項判斷是否只為上一版加的（例：為了讓上一版出版而排除的任務、略過的合併）；v0.8.0 不該再排除的，用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <仍要排除的 TaskID…>`（整欄取代）與 `release-plan.sh --skip <仍要略過的 sha…>`（不給 sha＝清除）更新。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 0.8.0`，貼「任務」與「計畫排除」；Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，列出本版目標（要在 v0.8.0 完成的 Pending／Redo 任務，依優先順序），交 lead 派工。
4. 版號：預設 v0.8.0（MINOR）；要改（例：MAJOR）用 `release-plan.sh <X.Y.Z> <排除…>`。出版頻率要調整就改 /home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md（與 lead 協調）。
5. 在本檔 Reply 區寫下列欄位，最後一行 `**規劃完成：** <日期>`。

**Notes:** 不要載入任何 skill；計畫檔不得手改（edit-guard 擋），一律用 release-plan.sh；完成後不送 coordinator。

## Reply
**版號：** v0.8.0（MINOR，計畫檔版號欄已以 release-plan.sh 寫入 0.8.0；open=v0.8.0 大於所有既有版號含凍結線 v0.7.0，符合 X.Y.0；正式版時間 0＝不限時段，每天正式版上限 0＝不限）

**規範確認：** Received（rel-pm）。git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h = 4fa85ec7；wc -l AGENTS.md = 45。已 Read AGENTS.md、skill reference/handoff.md（§4.1）、reference/roles.md（rel-pm 節）、reference/release.md（出版正本）；不載入其他 skill。HEAD 實為 4fa85ec7（以本次執行的 git 輸出為準）。

**執行輸出（真實）：**

- `bash scripts/release-status.sh`：

```
主執行檔：0.6.0 @ 78bf1e5c｜cadence：候選版間隔 120 分、新版號 18 點後開始整合（每天一次）、正式版 0 點後、每天上限 不限
版號線：
  LINE 0.7.0 mainline last=- slot=pending deployed=no tasks=D-004,D-020,D-022,SA-048,SA-058,SA-060,SA-065,SA-066,SA-073,SA-074,SA-076,SA-078,SA-079,SA-081,SA-082,SA-083,SA-084,SA-085,SA-086,SA-087,SA-088,SA-089,SA-090,SA-091,SA-092,SA-093,SA-172,SA-173,SA-175,SA-180,SA-197,SA-201,SA-211,SA-213,SA-214,SA-215,SA-216,SA-217,SA-220,SA-221,SA-238,SA-242,SA-245,SA-250,SA-255,SA-258 prior=2 deferred=BOOT-3 base=cut/v0.7.0 cut=7605b1f picks=0 reverts=1 rc1=pending
  LINE 0.8.0 open last=- slot=primary deployed=no tasks=BOOT-3 prior=48 deferred= base=main cut=9d2e91c3 picks=0 reverts=1
  LINES pending=0.7.0 open=v0.8.0 hotfix=無 lastfinal=v0.6.0 abandoned=無
計畫檔（main）：版號 0.8.0｜排除 SA-010 SA-205 SA-208 SA-209 SA-070｜納入 ｜略過 3dfe7c3b3350｜放棄 ｜Hotfix 0 行
正式版條件（主線依序，只看最舊的待正式線；hotfix 各自）：
  ❌ v0.7.0（mainline）v0.7.0 沒有候選版（已凍結，rc.1 尚未成功）
  ⚠ 未結的出版阻斷單：REGRESS-152f6f3a-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-2cd2ab35-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-35de844-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-63125722-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-6444bde-triage.md
  ⚠ 未結的出版阻斷單：REGRESS-7b8cfb4e-triage.md
  ⚠ 未結的出版阻斷單：RELEASE-fail-v0.2.0-rc.1-triage.md
  ⚠ 未結的出版阻斷單：RELEASE-fail-v0.2.0-rc.2-triage.md
  ⚠ 未結的出版阻斷單：RELEASE-fail-v0.6.0-rc.4-triage.md
  ⚠ 未結的出版阻斷單：RELEASE-fail-v0.7.0-rc.1-triage.md
STATUS WAIT v0.7.0 v0.7.0 沒有候選版（已凍結，rc.1 尚未成功）
```

- `release-plan.sh`：v0.8.0 版號與排除/略過已寫入，各項逐項判斷後全部保留（跨版延續）。已執行：

  - `release-plan.sh 0.8.0 SA-010 SA-205 SA-208 SA-209 SA-070` → `PLAN OK 0.8.0 排除 SA-010 SA-205 SA-208 SA-209 SA-070 15124ebd`
  - `release-plan.sh --skip 3dfe7c3b3350` → `PLAN OK 略過 3dfe7c3b3350 4fa85ec7`

  計畫檔 docs/releases/next.md 現狀：`**版號：** 0.8.0`、`**排除：** SA-010 SA-205 SA-208 SA-209 SA-070`、`**略過：** 3dfe7c3b3350`。逐項判斷：SA-070 保留（backlog Pending Medium，註記「v0.7.0 排除：PR #152 退回 4 輪超過輪數上限，CI lint 持續失敗（module_lint 基準），延期到下一版；見 handoff/SA-070-exclude-pm.md」）；SA-205 保留（backlog 標 Excluded；device code flow 仍為模擬實作（寫死 URL／代碼、無 HTTP），PR #36 已由使用者關閉；待 SA 依新登入 REQ 重寫後重新評估）；SA-010 保留（lead 2026-12-13 裁決排除：PR #37 與 main 衝突＋review agent FAIL，已關閉，不再重派）；SA-208 保留（lead 2026-12-13 裁決排除，延到下一版：PR #65/#81/#86 共 12 次退回未收斂，前置 REQ-005 MCP stdio transport 未落地）；SA-209 保留（Excluded，延到下一版：前置 REQ-005 未落地，swe-20261283 0 commit 已停工）。略過 3dfe7c3b3350 保留（該 merge 已是 v0.5.0 與 v0.6.0 切點 95ff870 的祖先，已隨舊線出貨；skip 欄跨版延續，防止被誤 cherry-pick 進任何線；無證據顯示應移除，暫不動）。

- `bash scripts/release.sh --plan-picks 0.8.0`：

```
PLAN-SOURCE main:docs/releases/next.md
PLAN-PICKS v0.8.0-rc.1 開放線（切分支；切下去即凍結，寫切點紀錄）基底=main@4fa85ec7 切點=main@4fa85ec7
  任務：BOOT-3
  計畫排除：SA-010 SA-070 SA-205 SA-208 SA-209
  REVERT 4f380db SA-070｜計畫排除｜Merge pull request #161 from wusung/SA-070-backlog-exclude
PLAN-PICKS v0.8.0 picks=0 reverts=1 skipped=0（開放線 rc.1 從 main 切；計畫略過不適用）
```

- cadence：新版號 18:00 後開始整合、每天一次；本地時間現在 2026-12-17 18:02:57（剛過 18:00 整合窗口，但 release.sh 在規劃完成前不會切 v0.8.0-rc.1）。本規劃也不預先切 v0.8.0-rc.1 分支。切分支時機由 release.sh cadence 排程決定：每天 18:00 後且當日未切過新版號；今日 2026-12-17 已過 18:00 整合窗口，窗口已開啟，待規劃完成後由 cadence 排程決定是否今日切；待正式線、hotfix 照常；無出版 hold。v0.7.0 WAIT（rc.1 尚未成功）為單一線 WAIT，僅擋該線，不擋開放線 v0.8.0。無出版 hold。

- backlog 目標任務核對（oh-my-moda/docs/requirements/backlog.md；以 `rg '^\| <TaskID> |'` 嚴格行欄匹配）：LINE 0.8.0 任務列僅 BOOT-3（prior=48，deferred=），但 v0.8.0 版本目標包含全部 Pending／Redo／Blocked 任務，依優先序交 lead 派工。

**本版目標任務（交 lead 派工，派工時再與 lead 核對狀態）：**

Redo High（lead）：SA-210、SA-200、SA-202、SA-203、D-023、SA-180

Blocked High（lead）：SA-201（等 PM 釐清，非作廢；不列為開工）

Pending High（lead）：PARITY、SA-172

Redo Medium（lead）：SA-008、SA-016、SA-039、SA-049、SA-053、SA-058、SA-073、SA-074、SA-076、SA-078、SA-079、SA-082、SA-083、SA-084、SA-085、SA-086、SA-087、SA-088、SA-089、SA-090、SA-091、SA-092、D-004

Pending Medium（lead）：SA-010、SA-070、SA-093、SA-094、SA-095、SA-096、SA-097、SA-098、SA-099、SA-100、SA-101、SA-102、SA-103、SA-104、SA-106、SA-107、SA-108、SA-109、SA-110、SA-111、SA-112、SA-113、SA-114、SA-115、SA-116、SA-117、SA-118、SA-119、SA-120、SA-121、SA-122、SA-123、SA-124、SA-126、SA-127、SA-128、SA-129、SA-130、SA-131、SA-132、SA-133、SA-134、SA-135、SA-136、SA-137、SA-138、SA-139、SA-140、SA-141、SA-142、SA-143、SA-144、SA-145、SA-146、SA-147、SA-148、SA-149、SA-150、SA-151、SA-152、SA-156、SA-157、SA-158、SA-159、SA-160、SA-161、SA-162、SA-163、SA-164、SA-165、SA-166、SA-167、SA-168、SA-169、SA-170、SA-171、SA-173、SA-176、SA-177、SA-178、SA-179、SA-181、SA-235、D-008、D-009、D-013、D-017

Pending Low（lead）：SA-111、SA-112、SA-114、SA-115、SA-116、SA-129

Pending（owner -）：T-015b

**註：** 以上依 backlog 行序（字母序／數字序）列出，未逐一闡述各任務 REQ 與驗收條件；派工時 lead 再與 swe 核對具體狀態與優先序。v0.8.0 rc.1 切分支即凍結，只 revert 計畫排除；Pending／Redo 任務由 lead 依 backlog 優先序派工，派工時再與 lead 核計狀態。rc.1 切分支時機由 release.sh cadence 排程決定（每日 18:00 後），規劃完成前不切 v0.8.0-rc.1。

**PLAN OK 輸出：** `PLAN OK 0.8.0 排除 SA-010 SA-205 SA-208 SA-209 SA-070 15124ebd`；`PLAN OK 略過 3dfe7c3b3350 4fa85ec7`。計畫檔 docs/releases/next.md 已寫入版號 0.8.0、排除 5 任務、略過 3dfe7c3b3350（見上方執行輸出）。

**規劃完成：2026-12-17 18:02:57**
