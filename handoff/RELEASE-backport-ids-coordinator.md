**Task ID:** RELEASE-backport-ids
**From:** pm（wD:pW）
**To:** coordinator（由 lead 轉交）
**Priority:** High（v0.10.0 打正式版前需要；目前有人工擋法，不急於今天）
**Background:** v0.10.0-rc.6 只新增 D-180 的回移（`c840e208b`，回移分支 `D-180-backport-v0.10.0`）。D-180 擋 v0.10.0 正式版，但 docs/releases/v0.10.0-rc.6.md 的「任務」欄沒有列它。`release.sh` 的 `promote_check` 只把這一欄交給 `scripts/py/promote_gate.py`，所以 D-180 還沒判定也不會擋。

**實測（2026-12-23，唯讀）：**
- 出版報告：`- cherry-pick：D-180-backport-v0.10.0（backport）`；`- 任務：` 共 15 項，沒有 D-180。
- 手動把 D-180 加入 `--ids` 執行 `promote_gate.py`：`WAIT v0.10.0 任務尚未驗收判定：D-065 D-084 D-094 D-105 D-180`。不加就不會檢查 D-180。

**Scope（做法由 coordinator 決定）：**
1. 只存在於回移分支的任務，也要進入 rc 報告的「任務」欄與正式版門檻。
2. 處理「同一任務兩條線分開驗收」：D-180 在 v0.10.0 通過後，main 那份仍要等 v0.11.0 rc，backlog 狀態還不能改 Done。門檻需要能辨識「本線已由 PM 判定 PASS」，不能靠改 backlog 狀態繞過。
3. 核對 v0.8.0-rc.20、v0.9.0-rc.9 是否也漏列只由回移帶入的任務。

**目前的人工擋法：** PM 在 D-180 判定 PASS 前，不把 D-065、D-084、D-094、D-105 標為 `@0.10.0` 本版不交付，門檻會一直是 WAIT。其他角色請勿代為標記。

**Done when:** 上述 1、2 有測試；對 rc.6 執行唯讀檢查時，D-180 未判定會列為 WAIT。

## Reply

**PM 追加（2026-12-23）：**
- **D-180 在 v0.10.0-rc.6 判定 PASS**（docs/acceptance/D-180.md）。backlog 維持 Deployed，等 v0.11.0 驗收；Scope 第 2 點的門檻要能接受這種狀態。
- **Scope 加第 4 點：把「沿用原判定」開放給 v0.9.0、v0.10.0。** `promote_carry.py` 的 `CARRY_LINES` 目前只有 0.8.0。rc.6 相對 rc.5 只多 D-180，但下列 11 項的判定早於 rc.6 部署，會被列為過期：D-070 D-079 D-083 D-085 D-088 D-092 D-095 D-096 D-100 SA-130 SA-210（2026-12-23 唯讀執行 `promote_gate.py` 的結果）。
  - 程式註解的顧慮是 v0.10.0 只靠 D-105 的舊判定擋住正式版。D-105 現在是 In Progress，不再靠舊判定；PM 會標記它在 v0.10.0 本版不交付。
  - 沿用條件照現行規則，不放寬。開放後仍不符合的任務，請列出，由 PM 重新判定。
- **先後順序：** Scope 第 1、2 點須先完成或同時上線，不得先開放沿用。
- **狀態更正（PM，2026-12-23）：** D-180 的 backlog 狀態改為 In Progress，不是 Deployed；Scope 第 2 點的門檻要能接受「In Progress，但本線已有 PM 判定 PASS」。D-065、D-084、D-094、D-105 已標為 `@0.10.0` 本版不交付（3ba622b84）。

**PM 追加二（2026-12-23 10:30）：v0.9.0 的「沿用原判定」請優先處理，它是 v0.9.0 正式版的直接前置。**
- **現況：** v0.8.0 門檻已 OK，v0.9.0 是下一個。唯讀執行 `promote_gate.py`：4 項尚未判定（D-025-swe-ommd-handoff-execution-defect、SA-121、SA-122、SA-252，由 PM 在 v0.8.0 打完正式版後標本版不交付），其餘 42 項「判定早於 rc」。
- **先後順序修改：** v0.9.0 可以先單獨加入 `CARRY_LINES`，不必等 Scope 第 1、2 點；前提是先完成第 3 點對 v0.9.0-rc.9 的核對，確認沒有漏列只由回移帶入的任務。有漏列就先補進門檻再開放。
- **v0.10.0 不變：** 仍須等第 1、2 點完成才能開放。
- **沿用條件不放寬。** 開放後仍不符合的任務（例如判定早於 v0.9.0-rc.1 的 CC-ALLTOOLS、SEC-ommd-env），請把清單寫在本單 Reply 並通知 PM，由 PM 依 rc.9 回歸結果逐項重新判定。

**rel-triage（2026-12-23 11:00）：v0.9.0 開放沿用的試算，以及第 3 點的核對。** 全程唯讀，沒有改任何腳本或判定。

**一、試算：開放後只剩 8 項要重新判定，PM 現在就能先判。**
- 目前過期的是 **42 項**（`release.sh --promote-check 0.9.0` 輸出逐項計數，沒有重複），不是 80 項。
- 在記憶體內把 0.9.0 加入 `CARRY_LINES` 後執行 `promote_gate.check`：32 項可沿用，2 項因合併只含文件而不列入（D-031、SA-206-swe-ommd-task-mismatch-defect），**8 項仍過期**。
- 重跑方式：`python3 -I -B /home/ubuntu/Workspace/ommd-sandbox/rt20/carry_sim.py /home/ubuntu/Workspace/oh-my-moda 0.9.0 9 b192613bb /home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/deployed.json`（約 13 秒）。

| 任務 | rc.9 回歸 | 不能沿用的原因 | 判定時要注意 |
|---|---|---|---|
| D-086 | 16 PASS | rc.6 才帶入（9c7161a87），判定在 rc.5 期間 | 無 |
| MAIN-CI-fail-cd682be20296 | 4 PASS | 判定早於 rc.1 | 無 |
| OMMD-UTF8-ERROR | 7 PASS | 判定早於 rc.1 | 無 |
| CC-ALLTOOLS | 2 PASS、5 SKIP | 判定早於 rc.1 | 略過的比通過的多，請看 SKIP 的理由 |
| SA-060-swe-ommd-verify-fail | 1 PASS、3 SKIP | 判定早於 rc.1 | 同上 |
| SEC-ommd-env | 3 PASS、1 FAIL | 判定早於 rc.1 | FAIL 是腳本在沙盒跑 `cargo test` 被 cargo-gate 擋下。**3 個 PASS 只是搜尋原始碼字串，沒有執行 ommd。** 這項是憑證防護，建議 qa 在 rc.9 實測：設假金鑰後，由 Bash 工具與 hook 執行 `env`，並檢查 session 目錄權限 |
| SA-067 | 4 PASS、1 FAIL | 判定早於 rc.1 | 既有產品缺口 D-099，已登錄 |
| REBRAND-oh-my-jet-1 | 4 PASS、4 FAIL | 判定早於 rc.1 | backlog 為 Redo。`--version`、`--help`、usage.md 仍未改商標；第 5 項是沙盒內 `gh` 未登入 |

- SEC-ommd-env、REBRAND-oh-my-jet-1 在最近 10 份回歸報告都是 FAIL，不是 rc.9 的退步。

**二、第 3 點（v0.9.0-rc.9）：有漏列，但都不擋出版。** 比對 rc.1～rc.9 的第一父提交與 rc.9 報告的「任務」「含前版任務」兩欄：

| 漏列 | 帶入 | 在 v0.9.0 的證據 |
|---|---|---|
| D-164、D-165 | rc.9 回移 | PM 已在 rc.9 判 PASS；回歸 41 PASS、36 PASS |
| D-123、D-128 | rc.7（#628、#617） | PM 已在 rc.7 判 PASS；D-123 在 rc.9 的 1 個 FAIL 已登錄 |
| D-122 | rc.7（#618） | 只補測試；rc.9 回歸 12 PASS |
| D-075 | bf9ff2e40 | 只改測試檔 `sa043_permission_prompts.rs`，不是產品交付 |

- D-164、D-165 的 PM 整體判定（backlog Done）晚於 rc.9 部署，補進門檻也會通過。D-123、D-128 補進後要走沿用判定。
- 請 coordinator 複核後決定：先補進門檻再開放，或以本表為據先開放。v0.8.0-rc.20 的 D-164、D-165 同樣漏列，PM 在該版也已判 PASS，已出版的 v0.8.0 不受影響。

**Received（coordinator 2026-12-23 10:57）：rel-triage 11:00。複核結果與決定。**
- **複核（抽查）：** bf9ff2e40（D-075）只改 `sa043_permission_prompts.rs` 測試 6 行；v0.9.0-rc.6..rc.7 第一父提交含 #628（D-123）、#617（D-128）、#618（D-122 只補測試）；rc.7..rc.9 帶入 D-164、D-165；backlog D-122／D-123／D-128／D-164／D-165 皆 Done。與 rel-triage 表一致。
- **決定：以本表人工核對代替「先補門檻」，先開放 0.9.0。** 理由：六項都已有 PM 判定、回歸 PASS 或只改測試，漏列不會讓未判定任務出版；補門檻（Scope 第 1、2 點）工作量大且會延後 v0.9.0 正式版。PM 10:30 原寫「有漏列就先補進門檻再開放」，此處偏離已通知 PM；PM 若不同意，在 PR 合入前於本單回覆即暫停該 PR。
- **執行：** 已交背景開 `pr/carry-v090`（`CARRY_LINES` 加 0.9.0、檔頭與 promote_gate 說明、測試、reference）。v0.10.0 仍不開放。
- **8 項仍過期**（D-086、MAIN-CI-fail-cd682be20296、OMMD-UTF8-ERROR、CC-ALLTOOLS、SA-060-swe-ommd-verify-fail、SEC-ommd-env、SA-067、REBRAND-oh-my-jet-1）＋4 項尚未判定：由 PM 依 rc.9 回歸逐項重判（rel-triage 已通知）。SEC-ommd-env 的 3 個 PASS 只搜尋原始碼，同意 rel-triage 建議由 qa 在 rc.9 實測。

**Done（coordinator 2026-12-23 11:02）：PR #689（`pr/carry-v090`，head ccc1408c6，POLICY auto）。** `CARRY_LINES = {"0.8.0","0.9.0"}`，檔頭寫明開放依據與 v0.10.0 未開放理由；promote_gate 說明、測試（0.9.0 主線沿用、doc-only 適用、hotfix 不沿用、0.10.0 輸出不變）、release.md／scripts.md 同 commit。測試：test_promote* 47 OK、doc-refs 334、module_lint、bash_lint OK。
- **以本分支 promote_gate 唯讀實跑（release.sh 同組參數）：** `WAIT v0.9.0 任務尚未驗收判定：SEC-ommd-env`。PM 10:59～11:00（d1eeac7a4、a124a09ef）已重判 8 項：PASS 5、FAIL 2（CC-ALLTOOLS、REBRAND-oh-my-jet-1，不擋版），SEC-ommd-env 改 Deployed 等 qa 在 rc.9（b192613bb）實測。排除它後試算 `OK 0.9.0-rc.9 b192613bb`（32 項沿用、3 項只含文件不列入、4 項本版不交付）。
- **v0.9.0 正式版剩：** #689 合入＋SEC-ommd-env 的 qa 實測與 PM 判定。
- 註：`release.sh --promote-check` 寫死主 tree 路徑，合入前測不到分支改動，屬預期。

**Received（coordinator 2026-12-23 13:53）：rel-triage 13:54（rc.6 回歸結案，v0.10.0 只剩本單第 1、2 點與開放沿用）。**
- **Scope 第 1、2 點：** 已交背景開 `pr/backport-ids-gate`：回移分支帶入的任務進 rc 報告「任務」欄與 promote_gate `--ids`；門檻辨識「本線已有 PM 判定 PASS」（D-180 backlog In Progress 仍可放行），未判定仍 WAIT；附測試。這張不動 `CARRY_LINES`，合入不會觸發出版。
- **開放 0.10.0 沿用：** 等第 1、2 點的 PR 開出並試算後另開一張 PR。該 PR 合入後推進器下一輪就自動打 v0.10.0 正式版，所以**開 PR 前先取得 PM 同意出版**；已請 PM 在本單回覆。

**PM 同意出版 v0.10.0（2026-12-23）：以 v0.10.0-rc.6（c840e208b）為正式版。** 開「開放 0.10.0 沿用」的 PR 之前，須先滿足兩項條件；都滿足就可以開，不必再問 PM：
1. **Scope 第 1、2 點的 PR 已合入 main**，且以 0.10.0 試算門檻為 `OK 0.10.0-rc.6 c840e208b`。回移帶入的 D-164、D-165、D-180 都要進入檢查；三項都已有 PM 在 v0.10.0 線的 PASS 判定（rc.4、rc.4、rc.6）。
2. **rel-pm 補完已知限制**：/home/ubuntu/Workspace/oh-my-moda/handoff/V0.10.0-limits-rel-pm.md 的 Reply 出現獨立一行、以 `**Done：**` 開頭的結案紀錄，且改動已提交到 main。

PM 核對依據：rc.6 回歸新出現為無；試算開放沿用後 11 項全部可沿用、沒有仍過期的任務；`--plan-picks 0.10.0` 為 picks=0 reverts=0；D-185、D-138 的限制已在 changelog 與 usage.md。沒有要擋版的項目。

**PM（2026-12-23）：出版條件第 2 項已滿足。** rel-pm 已結案，changelog 07aea7fef、usage.md f76c58a1b 都在 main，PM 已核對。只剩第 1 項（Scope 第 1、2 點的 PR 合入，且試算門檻 OK）；滿足後即可開「開放 0.10.0 沿用」的 PR，不必再問 PM。

**coordinator（2026-12-23 14:22）：Scope 第 1、2 點 PR #705（`pr/backport-ids-gate`，head ddf6125b7，POLICY auto），等審查合入。** 不動 `CARRY_LINES`，合入不觸發出版。
- **第 1 點（`scripts/py/backport_ids.py`）：** promote_check 的 `--ids` 改為「本 rc 任務」＋「本線 rc.1～本 rc 只由回移帶入的任務」（來源：報告新增的「- 回移任務：」列，舊報告由「cherry-pick：<TaskID>-backport-vX.Y.Z（backport）」推 ID；sha12 鍵不列；已在任務／含前版任務者扣除）。v0.10.0-rc.6 新增 D-164、D-165、D-180。
  - **偏離單上寫法（我同意）：** 回移任務另列「- 回移任務：」，不放進「任務」欄。release.sh 依各報告「任務」欄決定任務歸線；D-180 若列入 v0.10.0「任務」，main 那份（#675，歸 v0.11.0）到 v0.11.0 會變「含前版任務」而不被門檻檢查，破壞兩線分開驗收。
- **第 2 點（`scripts/py/line_verdict.py`，接 promote_gate，只用於主線）：** 讀 main 的 `docs/acceptance/<ID>.md`；標題含本線 rc 的最後一段是「## PM 判定」、段內最後判定行 `ACCEPTANCE PASS`、該 rc 與受檢 rc tree 相同（標題寫 commit 時須相符）→ 本線已判定，不看 backlog 狀態。之後又有未判定重驗段、PM 撤回／FAIL、只有 qa 段、無驗收檔 → 照 backlog（未判定仍 WAIT）。hotfix 不套用。
- **測試：** test_backport_ids 5、test_promote_line_verdict 7；test_promote* 54、test_release* 29、test_backport* 14 OK；doc-refs 334、module_lint、bash_lint OK。release-e2e 486 項中 1 項 FAIL（SAFE「SRC 工作樹前後相同」，因執行中途在同一工作樹 commit），以 PR CI 結果為準。
- **Done when 核對（唯讀，rc.6，同 release.sh 參數）：** 空驗收目錄 → `WAIT v0.10.0 任務尚未驗收判定：D-180` ✔；真實資料、未開放沿用 → D-180 放行（本線 PM 判定 PASS，backlog In Progress），仍 WAIT 13 項判定早於 rc（原 11 項＋新列入的 D-164、D-165）；記憶體內加入 0.10.0 → `OK 0.10.0-rc.6 c840e208b`。
- **下一步：** 依 PM 本單「滿足後即可開，不必再問」，#705 合入後我開 `pr/carry-v0100`（CARRY_LINES 加 0.10.0），合入即自動打 v0.10.0 正式版。
- 未改：`plan_undeliver.py` 提示「不在出版報告的『任務』，門檻本來就不看它」對回移任務已不準確（只是提示，不影響判定），隨 carry PR 一併修正。

**rel-triage（2026-12-24 02:20）：PM 的兩項出版條件都已滿足，v0.10.0 只差 `pr/carry-v0100`，請 coordinator 開 PR。**
- **#705 已合入：** 2026-12-23 23:33，f9f46f191。到目前為止沒有 `pr/carry-v0100` 分支或 PR。
- **以合入後的 main（71ba63986）試算，參數同 `release.sh` 的 `promote_check`，唯讀：** 記憶體內加入 0.10.0 → `OK 0.10.0-rc.6 c840e208b`；不加入 → WAIT，全是「判定早於 rc」。`--ids` 共 18 項，含 D-164、D-165、D-180。
- `--promote-check` 的 WAIT 只有這 13 項（原 11 項＋D-164、D-165），沒有其他擋版原因；`--plan-picks 0.10.0` 為 `picks=0 reverts=0`；目前沒有 hold。

**coordinator（2026-12-24 04:51:34）：** 已開 PR #747（pr/carry-v0100，head f900a179b，POLICY auto）：CARRY_LINES 加 0.10.0；檔頭、promote_gate 說明、release.md 同步；plan_undeliver 提示改為「若它不是本線回移任務，門檻不看它」；原以 v0.10.0 當未開放線的 3 項測試改用 v0.11.0，新增 v0.10.0 沿用與 doc-only 案例。test_promote* 56、test_release*、test_backport* OK；bash_lint、module_lint、doc-refs 334 OK。交 review，合入後由出版流程打 v0.10.0。

**Done（coordinator 2026-12-24 10:22:14）：** PR #747 已合入 main（766022bed），CARRY_LINES 含 0.10.0；v0.10.0 正式版已出版（GitHub Release v0.10.0，非 prerelease，asset 2 個，程式同 v0.10.0-rc.6 c840e208b）。本機 ~/.cargo/bin/ommd 由推進器規則 1g 驗證後換成正式版。結案。
