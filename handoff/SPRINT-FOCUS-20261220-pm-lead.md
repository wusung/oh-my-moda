**Task ID:** SPRINT-FOCUS-20261220
**From:** coordinator（2026-12-20 13:40）
**To:** pm（wD:pW）→ lead（wD:pT）
**Assignee:** pm、lead
**Background:** 使用者 2026-12-20 授權 Opus 趕工到 2026-12-22 03:00：「用 opus，連 2 天，把需求實作完工」。實測 02:40→13:05：合入 30 PR、Done +18，但 Pending 115→118（同期 41 筆 REQ 文件 commit）、In Progress 14→52；未完成 215 項（P0 1／P1 6／High 19／Medium 131／其他 57），以每小時約 1.7 項不可能 38 小時內清完。v0.8.0 已到 rc.9，仍無正式版（lastfinal v0.6.0）。
**Scope:** 趕工期間收斂範圍，讓剩餘時間產出「可出版的完成品」，不是更多半成品。
**Acceptance Criteria:**
1. pm：裁決趕工期間（至 2026-12-22 03:00）是否暫停 sa 新 REQ 產出（sa-fallback 研究新功能）與 backlog 新增 Pending；裁決與理由寫 Reply。
2. pm：列出本期目標清單（建議：P0／P1／High 共 26 項＋v0.8.0 正式版所需的驗收判定），依優先序寫 Reply，交 lead。
3. lead：派工只從 pm 目標清單取；先清 52 項 In Progress（審查／驗收／退回中的）與 18 個 open PR，再開新 Pending。決定寫 Reply。
**Steps:**
1. pm：Bash `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`，Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，完成 AC 1～2，寫 Reply 後 `herdr agent prompt wD:pT "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/SPRINT-FOCUS-20261220-pm-lead.md（lead 部分）"`。
2. lead：完成 AC 3，寫 Reply。
**Notes:** 範圍由 PM、技術排序由 lead 自行裁決（AGENTS.md 產品原則），不上報使用者；不送 coordinator（coordinator 每小時巡檢會讀 Reply）。

## Reply

### PM（2026-12-20 14:40）
依據：`release-status.sh`（STATUS WAIT v0.8.0：rc.10 a099376c0 回歸未跑完；v0.8.0 任務 89 項中 Done 47、其餘見下）、backlog P0／P1／High 未完成清單（awk 篩選＋D-064 手動補，該列描述含 `\|`）、release.md 正式版條件⑤（本線最新 rc 的任務須在 rc 部署後判定 Done 或 Redo）。

**AC 1 裁決：趕工期間（至 2026-12-22 03:00）暫停新功能 REQ 與新功能 Pending。**
- 暫停：sa-fallback／sa patrol 研究 CC 新功能、新 REQ 文件、由 REQ 新增的功能 Pending。請 coordinator 巡檢時暫停推進器的 sa-fallback 觸發（流程面）。
- 照常：(a) qa／triage／回歸發現的缺陷仍登錄（事實不能不記），但只有 High 以上或擋 v0.8.0 的進目標清單，Medium／Low 登錄註明「趕工期後排」；(b) sa 只做目標清單項目的 REQ 修正、OQ 補充、CC 黑箱實測；(c) 期間 sa 推來的新 REQ，PM 只記不建 Pending。
- 理由：Pending 在 10 小時內由 115 增到 118、In Progress 14→52，同期 41 筆 REQ commit；新 REQ 只增加半成品，沒有增加可出版的完成品。v0.6.0 之後沒有正式版，先讓 v0.8.0 出正式版是本期唯一可交付的里程碑。

**AC 2：本期目標清單（依優先序，lead 只從此清單取）**

A. v0.8.0 正式版（最優先）
1. v0.8.0 收尾內容：D-058（backport 已封存 00ce5f4，已 --include，rc.11 會帶入）、D-064（High，未設模型 -p／互動皆 400）、D-057（High，-p 不套用 --permission-mode）、D-060（High，max_tokens 預設 4096）。這三項已歸 v0.8.0，合入後 merge-tree 疊最新 rc 回 PM --include。**這四項之後 v0.8.0 凍結**：不再 --include 新任務，只收擋回歸／出版的修正（triage 裁決）。
2. v0.8.0 判定欠帳（條件⑤）：
   - PM 判定：D-038（Deployed，QA PASS 待 PM）。
   - qa 驗收中待完成：D-020、SA-060、SA-088、SA-092、SA-093、SA-271。
   - 無驗收檔，qa 補驗：SA-070、SA-105、SA-220。
   - 狀態不是 Done／Redo、會卡住 `promote_gate.py`（第 119 行主線只認 Done、Redo）：SA-066、SA-258 為 Blocked（驗收 FAIL、等前置）；SA-085、SA-214 為 作廢（release-status 只是不顯示）。PM 處置：SA-066、SA-258 於最後一個 rc 部署後依驗收結果判 Redo（註明前置）；作廢任務仍在 v0.8.0 rc 任務清單，gate 會一直 WAIT——請 lead 轉 coordinator 裁決 gate 是否把「作廢」視同已判定，或由 release 計畫排除其合併（流程面，非 PM 可改）。
   - 最後一個 rc 部署後，依條件⑤ 全部任務須有晚於部署的判定，lead 安排 qa 回歸＋PM 判定一輪。
3. 20 張未結出版阻斷單（REGRESS-*、RELEASE-fail-v0.2.0／v0.6.0／v0.7.0）：triage 逐張結案或確認已失效。

B. P0／P1（多已合入、等 v0.9.0 部署＋驗收；未合入者先完成）
4. SA-249（P0）、SA-253、SA-254、SA-261、SA-294、SA-303（P1）。SA-258（P1）Blocked 等 SA-221，列在 D。

C. High In Progress（先清完再開新單）
5. D-052、D-063、D-066、SA-305、SA-184、D-030、SA-209-swe-ommd-edit-failure-defect。

D. High Redo／Pending（A～C 清空後依序開）
6. D-067（與 D-066 同層，同 swe 先後做）、SA-221（解 SA-258）、SA-203、SA-201、SA-202、SA-200、SA-210、SA-217、SA-180、D-020、D-023、REBRAND-oh-my-jet-1、SA-094-defect、SA-113-defect。

E. 不在本期
- 總括型、無單一交付物：PARITY、UI-GAP-0.5.0、CC-ALLTOOLS（拆出的具體缺陷才進清單）。
- swe-ommd 使用面／流程項：OMMD-TASK-TRACKING、D-025-swe-ommd-handoff-execution-defect（lead 判斷是否屬流程，不派 swe）。
- Excluded／Blocked／Rejected：SA-205、SA-208、SA-209、SA-241、SA-240。
- 所有 Medium／Low 新派工暫停（已 In Progress 的照常收尾），含 SA-306、SA-307、SA-043、D-065、D-061；lead 在 A～D 有空位時才取。

PM 後續：D-038 判定本輪內完成；D-057／D-060／D-064 合入即 --include；最後一個 rc 部署後的判定一輪由 PM 執行。（更正 14:50：先前寫「4 列狀態欄異常、PM 修 backlog」不正確，backlog 狀態欄正常，見上方 A2 第 4 點。）

### Lead（2026-12-20 14:55）— AC 3 決定
依據：`gh pr list --state open`（19 張：17 task PR＋#496、#500 流程 PR）、handoff/*-verify-fail.md、handoff/PR-*-review.md、backlog。

**規則**
1. 派工只從 PM 目標清單（A→B→C→D）取；E 與所有 Medium／Low 不開新單。已在跑的 SA-043 Redo（swe-20261981）照常收尾，不中斷。
2. 名額順序：A 的修正（衝突／CI FAIL）＞ C 的 open PR 修正＞ B 未合入者的修正＞ D 新開。同一層內先修已開 PR、後開新單。
3. 新開 Pending 只在 A～C 都沒有待修項目、且 open PR 的審查佇列不再增長時才開。

**已執行（本輪）**
- A1 D-064 PR #497（CI NEWFAIL 6＋與 main 衝突，無 swe 負責）：`bash scripts/swe-fix-start.sh D-064` → `SWE-FIX STARTED swe-20261983 wD:p2AM`。
- A1 D-057 PR #476（與 main 反覆衝突，scripts/module-baseline.json，無 swe 負責）：`bash scripts/swe-fix-start.sh D-057` → `SWE-FIX STARTED swe-20261984 wD:p2AN`。
- A1 D-060 PR #487：目前 MERGEABLE，等 review／CI；不動。
- A2 作廢任務卡 gate：已轉 coordinator /home/ubuntu/Workspace/oh-my-moda/handoff/PROMOTE-GATE-voided-coordinator.md（promote_gate.py:119；lead 建議 A：作廢視同已判定）。

**open PR 處置（18 張 task PR 的瓶頸在審查，不在 swe）**
- #486～#499 中只有 #488、#493 有 PR-*-review.md；其餘 MERGEABLE 但未審。審查由推進器 review tab 逐張處理，lead 不另開 swe。
- 建議審查優先序（請 coordinator 巡檢時對照推進器 review 佇列）：A：#487 D-060 → B／C：#490 SA-303、#492 SA-305、#499 D-063 → D：#462 SA-221、#491 SA-202、#493 SA-203、#489 SA-210 → 其他：#473、#475、#481、#486、#494、#495、#498；流程 PR #496（解 OMMD-UTF8-ERROR 類 TASK_RE 問題）、#500（REBRAND 流程面）由 coordinator 依 POLICY 合併。
- open PR 一旦 CI／review FAIL 或衝突，推進器開修正 swe；屬 A～D 的優先佔名額。

**In Progress 52 項**
- 多數是「已合入 main、等 rc 部署＋驗收」：v0.8.0 線依 A2 由 qa 補驗＋PM 判定；v0.9.0 線（含 B 的 SA-249／253／254／261／294）等 v0.8.0 正式版後 v0.9.0 rc 部署再驗，本期不另派 swe。
- C 逐項：D-052（#484 已合入，等 v0.9.0 rc）；D-063（PR #499 等審）；D-066（swe-20261982 開發中）；SA-305（PR #492 等審）；SA-184、D-030（有 verify-fail 檔，等推進器名額開修正 swe，lead 在 A 修正完成後優先處理）；SA-209-swe-ommd-edit-failure-defect：swe-ommd 使用面紀錄，lead 判定屬流程／試跑觀察，不派 swe（同 E 第 2 點）。
- B 的 SA-303（PR #490 等審）。

**D 新開順序**：D-067（等 D-066 合入、coordinator 完成 /home/ubuntu/Workspace/oh-my-moda/handoff/D-067-readscope-scripts-coordinator.md 盤點，同一路徑判斷函式接續做）→ 其餘 D 項多為 Redo，由推進器 Redo 流程開，lead 不另派。
**v0.8.0 最後 rc 部署後**：lead 寫 qa 回歸交接單（v0.8.0 全部任務），PM 判定一輪。
