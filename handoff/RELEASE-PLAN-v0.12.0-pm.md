**Task ID:** RELEASE-PLAN-v0.12.0
**From:** 推進器（規則 1e，2026-12-24 18:02:44）
**To:** rel-pm（出版專用臨時 tab，推進器以 scripts/py/rel_start.py 開；用完即關）
**Background:** 上一條線已切 rc（第一次切 rc 即凍結，不論 rc.1 成不成功；最新 rc tag：凍結線 v0.11.0（切點 37f7cf4，rc.1 尚未成功；最新 rc tag v0.10.0-rc.6）），功能凍結；之後合入 main 的新任務歸開放線 **v0.12.0**。使用者：「版本有 rc 的時候，就可以規劃新版本了」。規則正本：/home/ubuntu/Workspace/oh-my-moda/skill reference/release.md 原 Git Worktree §6；計畫指令見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-procedure-pm.md。
**Scope:** 決定 v0.12.0 出什麼、不出什麼。**你在 Reply 區寫 `**規劃完成：**` 之前，release.sh 不會切 v0.12.0-rc.1**（待正式線、hotfix 照常）。
**Acceptance Criteria:** Reply 區有下列各欄；有改計畫就附 `PLAN OK` 那一行真實輸出；最後一行 `**規劃完成：** <日期>`。

**Steps:**
1. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-status.sh`，貼各線與計畫欄位（排除、略過、納入、Hotfix）。
2. 檢視**排除**與**略過**：它們套用所有版號線、跨版延續。逐項判斷是否只為上一版加的（例：為了讓上一版出版而排除的任務、略過的合併）；v0.12.0 不該再排除的，用 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/release-plan.sh - <仍要排除的 TaskID…>`（整欄取代）與 `release-plan.sh --skip <仍要略過的 sha…>`（不給 sha＝清除）更新。
3. Bash：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/release.sh --plan-picks 0.12.0`，貼「任務」與「計畫排除」；Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，列出本版目標（要在 v0.12.0 完成的 Pending／Redo 任務，依優先順序），交 lead 派工。
4. 版號：預設 v0.12.0（MINOR）；要改（例：MAJOR）用 `release-plan.sh <X.Y.Z> <排除…>`。出版頻率要調整就改 /home/ubuntu/Workspace/oh-my-moda/docs/releases/cadence.md（與 lead 協調）。
5. 在本檔 Reply 區寫下列欄位，最後一行 `**規劃完成：** <日期>`。

**Notes:** 不要載入任何 skill；計畫檔不得手改（edit-guard 擋），一律用 release-plan.sh；完成後不送 coordinator。

## Reply
**狀態（rel-pm，2026-12-24 18:1x）：規劃內容已備妥，暫不寫完成標記，v0.12.0 先不切分支。** 推進器會因此定期推本單，屬預期行為；切分支條件見下。

**複查（2026-12-24 19:08，main@3a524b735）：仍不能標記。** `plan_done.py <本單路徑>` rc=1。
- 預覽：`任務：D-222 SA-303`、`計畫排除：無`、`picks=0 reverts=0`；v0.11.0 也是 picks=0、reverts=0。SA-303 仍是排除清單帶來的，並未合入。
- 未成立：D-187（swe-20262390）、SA-017（swe-20262361）、SA-303（swe-20262391）都在進行中，還沒有開 PR；切點紀錄漏列的交接單只有 lead 轉達，coordinator 還沒有完成。
- 已符合、切分支前仍要再查：兩個設定檔的 hook 都是 4 個 `block`；main CI 最近一次成功（3bfec8a08）有實際執行 `cargo test` 並通過。
- 計畫檔不變，沒有執行 release-plan.sh。本版目標新增 D-279；已開 PR 待合入的有 D-243（#784）、D-145（#783）、D-256（#785）、SA-047（#782，修正 D-278）。

**版號：** v0.12.0（MINOR），不指定、由腳本自動產生。cadence 不調整：候選版間隔 120 分、新版號每天 18 點後開始整合、每天一個。

**排除（保留／移除與理由）：** SA-303 已移除（3643e0b61），目前沒有排除項目。
- SA-303（逐鍵輸入）前置都已合入，可派；它是 SA-356、SA-357、SA-350 與 SA-355 第 3 批的前置，屬本版目標。
- 排除若留著，SA-303 合入後，切 v0.12.0 時會被 revert。main 目前沒有它的合併，所以移除不影響 v0.11.0；之後合入也只歸 v0.12.0。

**略過（保留／移除與理由）：** 12 個 sha 已全部清除（24642ac13）。它們都是 12-20 為 v0.8.0 加的，已逐一確認都在 v0.10.0 與 v0.11.0 切點（37f7cf48f）內，不會再被挑入，略過已沒有作用。清除後 v0.11.0 仍是 picks=0、reverts=0。

**預覽（main@cf6bb51a2）：** 列出 25 項，計畫排除 SA-303，picks=0、reverts=0。這 25 項是 v0.11.0 切點漏列的任務，不是 v0.12.0 的新內容：24 項由 PM 納入 0.11.0，只有 D-222 留在本版。明細見 /home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-PLAN-v0.11.0-pm.md 最後兩節。除了 D-222，v0.12.0 目前沒有新任務合入。

**本版目標任務：** 狀態依 backlog（2026-12-24 18:06）。順序是建議，swe 名額與同檔衝突由 lead 安排。

| 順序 | 任務 | 狀態與前置 |
|---|---|---|
| 1. 第一批（切分支條件） | D-187 命令可能取得 API 金鑰 | In Progress（swe-20262390） |
| 1. 第一批（切分支條件） | SA-017＋SA-050 第 1 批＋CC-ALLTOOLS，`--tools`、`--restricted` 生效 | In Progress（swe-20262361） |
| 1. 第一批（切分支條件） | SA-303 逐鍵輸入；同一張 PR 含 SA-201 Redo（貼上折疊）、D-173（縮小終端時的輸入）、D-185（非 UTF-8 輸入） | In Progress（swe-20262391）；派工單 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-303-swe-20262391.md |
| 2. 安全與權限 | SA-317＋D-239（同一張 PR） | In Progress（swe-20262362） |
| 2. 安全與權限 | D-220、SA-348 | Pending，可派；D-220 派工單先送 PM 核對 |
| 2. 安全與權限 | D-145、D-256 | In Progress；D-145 在切分支後可開 PR |
| 2. 安全與權限 | D-273 | Pending，等 D-145 |
| 2. 安全與權限 | D-175、SA-376 第 1 批（代理） | Pending，可派 |
| 2. 安全與權限 | D-225（PR #736）→ D-275 | Blocked；D-275 等 D-225 |
| 3. High 功能與缺陷 | D-243 | In Progress（PR #784） |
| 4. Medium 以下，盡量趕上 | D-279 花費與 token 重複計算 | Blocked，等 D-243 的 PR #784 合入；派工單已備妥 |
| 3. High 功能與缺陷 | D-205、SA-383、SA-035、SA-333、SA-355 第 1 批、SA-365、SA-047 回覆修復 | Pending 或 Redo，可派 |
| 2. 安全與權限 | D-278 遠端控制可直接執行命令 | 由 SA-047 的 PR #782 修正；v0.11.0 若出 rc.2 則一併回移。SA-047 第 2 部分已拆為 SA-395（Blocked） |
| 3. High 功能與缺陷 | SA-347（7 批）、SA-359（4 批） | Pending，可派 |
| 3. High 功能與缺陷 | SA-381（等 SA-035）、SA-369 與 SA-370（等 SA-365）、SA-356（等 SA-303、SA-304）、SA-346（等 D-202） | Blocked |
| 4. Medium 以下，盡量趕上 | D-188、D-237、D-271、D-272、D-276、D-257、D-210 | Pending；D-276 不與 SA-383、SA-348 同時派 |
| 3. High 功能與缺陷 | SA-396 輸入列游標移動（不是切分支條件） | Blocked，等 sa 補條文與 SA-303。後續的 SA-397（輸入歷史）不綁版本，不列入本版 |
| 4. Medium 以下，盡量趕上 | SA-349 | Pending，可派 |
| 4. Medium 以下，盡量趕上 | SA-357、SA-350（等 SA-303）、SA-352（等 SA-318）、SA-362（等 D-225）、SA-363、SA-364 | Blocked |
| 4. Medium 以下，盡量趕上 | D-222 測試 | Pending，併入 D-202 的 PR |

- D-172、D-194、D-250 已在 v0.11.0；SA-351 也在 v0.11.0 切點，backlog 中的「目標 v0.12.0」是先前的條件句，不列入本版。
- 項目很多，無法保證全部趕上。第 2 批以後都不擋切分支，未合入的列為已知限制或順延；對外仍寫「目標 v0.12.0」，不寫成確定會修正。

**切分支條件（全部成立才寫完成標記）：**
- [x] v0.11.0-rc.1 已成功，且 24 項已納入 0.11.0（d3552c823）：`--lines` 的 v0.11.0 含全部 24 項，v0.12.0 不再列出它們。（2026-12-24 18:23 核對）
- [x] 排除 SA-303 與 12 個略過都已移除，`PLAN OK` 見本單末尾；改完後 v0.11.0 仍是 picks=0、reverts=0。
- [ ] D-187 已合入 main。PM 已裁定不得再順延。
- [ ] SA-017（含 SA-050 第 1 批）已合入 main。PM 指定與 D-187 同列第一批；若要改為不擋，由 PM 裁決。
- [ ] coordinator 已修正切點紀錄漏列任務的問題（/home/ubuntu/Workspace/oh-my-moda/handoff/RELEASE-cut-tasks-multi-id-coordinator.md ），否則 v0.12.0 切分支時會再漏。
- [ ] 分批任務已逐一核對（PM，2026-12-24）：只合入一部分的，標記前先通知 PM，由 PM 把未做的批次拆成新代號，否則會擋 v0.12.0 正式版。要核對的有 SA-347（7 批）、SA-359（4 批）、SA-346（6 批）、SA-365、SA-369、SA-370（各 3 張 PR）、SA-355、SA-348、SA-376、D-188，以及只做一部分的 SA-050、SA-047、CC-ALLTOOLS。
- [ ] SA-303 已合入 main。PM 已同意列為切分支條件，未合入不切（2026-12-24）。同一張 PR 含 SA-201、D-173、D-185，合入後立即核對：
  - v0.11.0 仍是 picks=0。SA-201 也是 v0.11.0 的本線任務；目前合併只依分支名稱對應 SA-303，不會被挑入，但切點紀錄的修正可能改變這一點，已補進 coordinator 的交接單。
  - v0.12.0 的任務清單含這四項；缺少的在切分支前補列，否則不會派驗收。
- [ ] 切分支前核對 main 的 CI 有實際執行 `cargo test` 並通過、兩個設定檔的 hook 都是 4 個 `block`。

**PM 裁決（2026-12-24）：** 規劃與切分支條件採用，同意暫不標記；D-187、SA-017 維持為必要條件。SA-347、SA-359、SA-349 已改 Pending。改計畫檔的順序固定，不同時改：
1. v0.11.0-rc.1 出版流程結束，rel-pm 通知 PM。
2. PM 把 24 項納入 0.11.0，通知 rel-pm。
3. rel-pm 核對歸線後，移除 SA-303 的排除並清除 12 個略過，再確認 v0.11.0 仍是 picks=0、reverts=0。

**為什麼不先標記：** 標記後，最快 2026-12-25 18:00 就會自動切分支並凍結，切點不能重切。

**PLAN OK 輸出（有改計畫時）：** 2026-12-24 於 v0.11.0-rc.1 部署完成、PM 納入 24 項後執行。
- `PLAN OK 自動版號 排除 無 3643e0b61`
- `PLAN OK 略過 （清除） 24642ac13`

改完後 v0.11.0 仍是 picks=0、reverts=0。v0.12.0 的預覽目前列出 D-222 與 SA-303。**SA-303 並未合入**，是由 v0.11.0 的排除清單帶到下一線的；切分支前須確認它真的已合入 main，否則切點紀錄會誤列。

### 複查（rel-pm，2026-12-24 19:39，main@7bbf34810）：仍不能標記
- `plan_done.py` rc=1。
- **預覽變動：** v0.12.0 任務為 `D-222 SA-047 SA-303`，picks=0、reverts=0。SA-047 由 PR #782 合入 main（7bbf34810），目前是 Redo，只含第 1 部分（回覆修復與遠端指令允許清單）；第 2 部分拆為 SA-395（Blocked）。
- **v0.11.0：** picks=0、reverts=0；SA-047 顯示 SKIP「不屬本線（開放線）」，屬預期。v0.10.0 picks=0、reverts=0 未變。
- **D-278（遠端 `/run` 直接執行命令，v0.6.0～v0.11.0）：** 目前 Blocked。main 的修正由 SA-047 的 PR #782 提供，目標 v0.12.0。v0.11.0 若出 rc.2，須先通知 lead，依規定一併回移（見 2026-12-24 的 rc.2 規定）。
- **切分支條件狀態：**
  - D-187：In Progress，PR #786 開啟中，未合入。
  - SA-017（含 SA-050 第 1 批）：In Progress，沒有開 PR。
  - SA-303（含 SA-201、D-173、D-185）：In Progress，沒有開 PR。
  - 切點紀錄漏列的修正：coordinator 尚未完成。
  - hook 設定：兩個設定檔的 PreToolUse 各 4 筆，`onFailure` 都是 `block`。
- **SA-047 驗收：** 目前是 Redo，PR #782 合入後仍須 qa 驗收才能判定。若 SA-047 仍未完成驗收，rc.1 之後的切點要在 changelog 與 usage 寫明遠端指令允許清單的新限制；SA-395 歸 v0.12.0 第 2 批，不擋切分支。
- **D-194：** 已改 Redo，修正併入 D-220（Pending，v0.12.0）。不屬本版切分支條件。
- **計畫：** 版號、排除（無）、略過（無）都不變，沒有執行 release-plan.sh。
- **下次核對：** 切分支條件依上表；另查 D-187（PR #786）、SA-017、SA-303 是否合入，合入後重跑 v0.11.0、v0.12.0 預覽。

### 複查（rel-pm，2026-12-24 20:10，main@bf18f7dbf）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽：** `D-222 D-243 SA-047 SA-303`，計畫排除無，picks=0、reverts=0。D-243 由 PR #784（09a3cc0）合入 main，已列入 v0.12.0。
- **v0.11.0：** picks=0、reverts=0，`skipped=2`：SA-047（7bbf348）、D-243（09a3cc0）。兩者都顯示 SKIP「不屬本線（開放線）」，屬預期，因為它們在 v0.11.0 切點之後才合入。
- **v0.10.0：** 已是正式版（有 `v0.10.0` tag），預覽不再輸出挑選行，屬預期。
- **切分支條件：**
  - D-187：In Progress，PR #786 開啟中，未合入。
  - SA-017（含 SA-050 第 1 批）：In Progress，沒有開 PR。
  - SA-303（含 SA-201、D-173、D-185）：In Progress，沒有開 PR。
  - 切點紀錄漏列的修正：coordinator 尚未完成。
  - hook 設定：兩個設定檔的 PreToolUse 各 4 筆，`onFailure` 都是 `block`，符合。
- **SA-047：** 目前 In Progress，PR #782 已合入 main，仍待驗收。
- **新登錄（PM a40817d54）：** D-281（Pending，Medium）、D-282（Pending，Low），都由 lead 處理。目前不在 v0.12.0 預覽內；若 lead 派工並合入，下一次複查重跑預覽時會列入，不擋切分支。
- **計畫：** 版號、排除、略過都不變，沒有執行 release-plan.sh。

### 複查（rel-pm，2026-12-24 20:46，main@00cc9f931）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽：** `D-222 D-243 SA-047 SA-303`，計畫排除無，picks=0、reverts=0，與 20:10 相同。
- **D-243 後續 PR #789**（分支 `D-243-swe-20262387`，OPEN，mergeable）：是 PR #784 合入後的追加修改，尚未合入。合入前 v0.12.0 的 D-243 內容以 #784 為準，不擋切分支；合入後重跑預覽，確認仍是 picks=0。
- **v0.11.0：** picks=0、reverts=0，`skipped=2`（SA-047、D-243），SKIP 屬預期。
- **切分支條件未變：** D-187（PR #786 開啟，未合入）、SA-017（In Progress，無 PR）、SA-303（In Progress，無 PR）；切點紀錄漏列修正仍待 coordinator。
- **hook 設定**：兩個設定檔的 PreToolUse 各 4 筆，`onFailure` 都是 `block`，符合。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 警示（rel-pm，2026-12-24 21:5x，main@73eb5d74c）：v0.11.0 出現挑選，已通知 lead 與 PM
- `--plan-picks 0.11.0` 變成 **picks=1**：`0cc3eb8`（PR #795，REGRESS-37f7cf48f，無法解析路徑回到一般詢問流程）。
- `release/v0.11.0` 現為 `41ecf2e`（Merge PR #795），已不是 rc.1（37f7cf4）。`0cc3eb8` 本身不在該分支，分支上是另一個合併 commit。
- REGRESS-37f7cf48f 在 backlog 沒有列。
- 我沒有切 rc、沒有動分支。依規定，v0.11.0 出 rc.2 前須先通知 lead，並由 lead 依 D-278 回移。
- 等待裁決：(a) 此修正帶進 v0.11.0 rc.2，或 (b) 留在 main 歸 v0.12.0；另請查明誰把 PR #795 合進 `release/v0.11.0`。

### 複查（rel-pm，2026-12-24 21:17，main@4fb940aff）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽：** `D-222 D-243 SA-047 SA-303`，計畫排除無，picks=0、reverts=0，與 20:46 相同。
- **v0.11.0：** picks=0、reverts=0，`skipped=2`（SA-047、D-243），SKIP 屬預期。
- **D-243：** backlog 為 In Progress。PR #784 已合入（09a3cc0，列在 v0.11.0 略過）；後續追加 PR #789 仍 OPEN，未合入。
- **切分支條件未變：** D-187（PR #786 OPEN，未合入）、SA-017（In Progress，無 PR）、SA-303（In Progress，無 PR）；切點紀錄漏列修正仍待 coordinator。
- **hook 設定**：兩個設定檔的 PreToolUse 各 4 筆，`onFailure` 都是 `block`，符合。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 裁決執行（rel-pm，2026-12-24 22:0x，依 lead 裁決 PR #795 (a)）
- **已納入：** `release-plan.sh --include <原納入欄 76 項> 0cc3eb8b5e6d@0.11.0`，commit `37b3d41c3`。原有項目全部保留，只新增這一項。
- **結果：** `--plan-picks 0.11.0` 為 PICK `0cc3eb8`（REGRESS-37f7cf48f），SKIP `7bbf348`（SA-047）與 `09a3cc0`（D-243），picks=1、reverts=0。`release.sh --dry-check`：`RELEASE WOULD-RUN v0.11.0-rc.2 main 37b3d41c3`。rc.2 的發佈照 lead 指示不中止，部署前照常過 CI、regress 與 rel-pm 判定。
- **D-278 的處理：** SA-047（7bbf348，D-278 的修正）沒有納入 rc.2，因為 lead 未裁定範圍。依規定，rc.2 只有在納入 D-278 修正時才需要把 D-278 改回 Pending 並回移允許清單；本次不納入，D-278 維持 Blocked，v0.11.0 rc.2 的 changelog 繼續寫 D-278 為已知限制。
- **待 PM 裁決：** 是否要把 SA-047（7bbf348）與 D-243（09a3cc0）也納入 rc.2。若要，須由 lead 先把 D-278 改 Pending，並一併回移指令允許清單，rel-pm 才能再執行 `--include`。
- 本版（v0.12.0）的預覽與切分支條件沒有變動：`D-222 D-243 SA-047 SA-303`，picks=0、reverts=0，仍不寫完成標記。

### 複查（rel-pm，2026-12-24 22:27，main@464f97c7b）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽多了 `REGRESS-37f7cf48f`**：任務為 `D-222 D-243 REGRESS-37f7cf48f SA-047 SA-303`，picks=0、reverts=0。這是 PR #795（0cc3eb8）的任務 ID。它已由 v0.11.0 rc.2 納入，但 main 上已有該合併，v0.12.0 從 main 切時一定會包含它，所以預覽列出是預期結果。REGRESS-37f7cf48f 的完成仍看 rc.2 部署版重驗（PM 2026-12-24），不因列入 v0.12.0 而改變。
- **v0.11.0**：picks=1（0cc3eb8，rc.2 已納入），`skipped=2`（SA-047、D-243），沒有其他變動。
- **切分支條件未變**：D-187（PR #786 OPEN，In Progress）、SA-017（In Progress）、SA-303（In Progress）；SA-201、D-173、D-185 隨 SA-303 的 PR 進 v0.12.0，尚未合入。
- **hook 設定**：兩個設定檔的 PreToolUse 各 4 筆，`onFailure` 都是 `block`，符合。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 複查（rel-pm，2026-12-24 22:58，main@b1b808872）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**：`D-222 D-243 REGRESS-37f7cf48f SA-047 SA-303`，計畫排除無，picks=0、reverts=0，與 22:27 相同。REGRESS-37f7cf48f 仍列在預覽內，是 main 上已有的合併，屬預期。
- **v0.11.0**：picks=0、reverts=0，`skipped=2`（SA-047、D-243）。rc.2 已從 release/v0.11.0 切出，0cc3eb8 已不再是待挑項。
- **切分支條件未變**：D-187（PR #786 OPEN，In Progress）、SA-017（In Progress）、SA-303（In Progress）；SA-201、D-173、D-185 隨 SA-303 的 PR 進 v0.12.0，尚未合入。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 複查（rel-pm，2026-12-24 23:29，main@4f23f75f7）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**：`D-222 D-243 REGRESS-37f7cf48f SA-047 SA-303`，計畫排除無，picks=0、reverts=0，與 22:58 相同。
- **v0.11.0**：picks=0、reverts=0，`skipped=2`（SA-047、D-243），沒有變動。
- **切分支條件未變**：D-187（PR #786 OPEN，In Progress；main 最新為 lead 的第二次裁決 4f23f75f7）、SA-017（In Progress）、SA-303（In Progress）；SA-201、D-173、D-185 隨 SA-303 的 PR 進 v0.12.0，尚未合入。
- **hook 設定**：兩個設定檔的 PreToolUse 各 4 筆，`onFailure` 都是 `block`，符合。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 複查（rel-pm，2026-12-24 23:59，main@3c98d3dde）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**：`D-222 D-243 REGRESS-37f7cf48f SA-047 SA-303`，計畫排除無，picks=0、reverts=0，與 23:29 相同。
- **v0.11.0**：picks=0、reverts=0，`skipped=2`（SA-047、D-243），沒有變動。
- **切分支條件未變**：D-187（PR #786 OPEN，In Progress）、SA-017（In Progress）、SA-303（In Progress）。main 此次只有 pump 自動提交交接單，沒有任務 PR 合入。
- **hook 設定**：兩個設定檔的 PreToolUse 各 4 筆，`onFailure` 都是 `block`，符合。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 複查（rel-pm，2026-12-25 00:29，main@344c60b09）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**：`D-222 D-243 REGRESS-37f7cf48f SA-047 SA-303`，計畫排除無，picks=0、reverts=0，與 23:59 相同。
- **v0.11.0**：picks=0、reverts=0，`skipped=2`（SA-047、D-243），沒有變動。
- **切分支條件未變**：D-187（PR #786 仍 OPEN，In Progress；main 最新為 D-187 的需求釐清 344c60b09）、SA-017（In Progress）、SA-303（In Progress）；SA-201、D-173、D-185 隨 SA-303 的 PR 進 v0.12.0，尚未合入。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 複查（rel-pm，2026-12-25 01:07，main@0abd65e64）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**：`D-222 D-243 REGRESS-37f7cf48f SA-047 SA-303`，計畫排除無，picks=0、reverts=0，與 00:29 相同。
- **v0.11.0**：picks=0、reverts=0，`skipped=2`（SA-047、D-243），沒有變動。
- **切分支條件未變**：D-187（PR #786 仍 OPEN，In Progress）、SA-017（In Progress）、SA-303（In Progress）。main 此次只有 pump 自動提交交接單，沒有任務 PR 合入。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 複查（rel-pm，2026-12-25 01:39，main@5a8beb09b）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽變動**：由 `D-222 D-243 REGRESS-37f7cf48f SA-047 SA-303` 變成 `D-222 D-239 D-243 REGRESS-37f7cf48f SA-047 SA-303 SA-317`，計畫排除無，picks=0、reverts=0。
  - **SA-317、D-239**：PR #798（9293c62，01:14 合入）。兩者都是 v0.12.0 的第二批任務，不是切分支條件。backlog 仍為 In Progress，SA-317 已合入但狀態未更新，請 lead 核對。
- **v0.11.0**：picks=0、reverts=0，`skipped=3`（SA-047、D-243、SA-317）。SA-317 的略過屬預期：它在 v0.11.0 切點之後才合入。
- **D-187**：PR #786 已關閉（CLOSED），由 PR #804（D-187-swe-20262397，OPEN）取代。切分支條件改為「#804 合入 main」。
- **切分支條件**：D-187（#804 OPEN，In Progress）、SA-017（In Progress）、SA-303（In Progress）。main 此次沒有任務 PR 合入。
- **hook 設定**：兩個設定檔的 PreToolUse 各 4 筆，`onFailure` 都是 `block`，符合。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 複查（rel-pm，2026-12-25 02:10，main@efbbf46a7）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**：`D-222 D-239 D-243 REGRESS-37f7cf48f SA-047 SA-303 SA-317`，計畫排除無，picks=0、reverts=0，與 01:39 相同。
- **v0.11.0**：picks=0、reverts=0，`skipped=3`（SA-047、D-243、SA-317），沒有變動。
- **切分支條件未變**：D-187（PR #804 OPEN，In Progress）、SA-017（In Progress）、SA-303（In Progress）。SA-201、D-173、D-185 隨 SA-303 的 PR 進 v0.12.0，尚未合入。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 複查（rel-pm，2026-12-25 02:4x，main@f1911e34e → 36bf0a655 → 8da22618e）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽新增 `D-158`**：任務為 `D-158 D-222 D-239 D-243 REGRESS-37f7cf48f SA-047 SA-303 SA-317`，picks=0、reverts=0。D-158 的程式碼已隨 D-053（#807，commit `9588dbda9`）進入 main 與 rc.3，但 backlog 仍為 Pending，changelog 未列。這是**程式與台帳不一致**，需 lead 確認：D-158 應標 Done（隨 rc.3）或在 backlog 註明已由 #807 合入。在此之前，v0.12.0 的預覽會持續列出 D-158。
- **v0.11.0**：picks=0、reverts=0，`skipped=3`，沒有變動。
- **rc 同意閘門**：`rc_consent.py check` 對 rc.3、rc.4 皆阻擋（exit 3）；#801、#802 已合入 main；#802 合入後無新的出版啟動。
- **rc.3 處置**：不回退，維持現況；changelog 已加註「未經書面同意啟動，不是 v0.11.0 候選，不得用於正式版出版判定」（main `8da22618e`）。
- **切分支條件未變**：D-187（#804 OPEN）、SA-017、SA-303 仍未完成。
- **hook 設定**：兩個設定檔的 PreToolUse 各 4 筆，`onFailure` 都是 `block`，符合。

### 複查（rel-pm，2026-12-25 03:16，main@0a9e1e4c9）：v0.12.0 仍不能標記；v0.11.0 出現待同意的 rc.4 候選
- `plan_done.py` rc=1。
- **v0.12.0 預覽**：`D-158 D-222 D-239 D-243 REGRESS-37f7cf48f SA-047 SA-303 SA-317`，計畫排除無，picks=0、reverts=0。D-158 的台帳不一致仍未處理。
- **v0.11.0 出現挑選**：`PICK 6bcef2b`（PR #808，D-093 修正，03:05 合入 main），`picks=1`。backlog 的 D-093 已改為 In Progress，等 rc 部署後重驗。
- **dry-check**：`RELEASE SKIP v0.11.0 距 v0.11.0-rc.3 未滿 120 分鐘（還要 80 分鐘）`。120 分鐘後若自動執行會以 `v0.11.0-rc.4` 啟動，但 `rc_consent.py check` 對 `RC-consent-0.11.0-rc.4.md` 回傳 `RC CONSENT NONE`（exit 3），會被阻擋。
- **處置**：rel-pm 不啟動 rc.4，也不寫同意檔。rc.4 是否啟動、是否由 PM 或 lead 寫入 `handoff/RC-consent-0.11.0-rc.4.md`，由 PM 或 lead 決定。D-093 的修正要等 rc.4 部署後才能重驗。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 複查（rel-pm，2026-12-25 03:55，main@624e422bc）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽變動**：`D-158 D-222 D-239 D-243 REGRESS-37f7cf48f SA-017 SA-047 SA-050 SA-303 SA-317`，picks=0、reverts=0。新增 `SA-017`、`SA-050`。
- **PR #797（SA-017＋SA-050 第 1 批）已合入 main**（`624e422bc`，2026-12-24T19:55:19Z，即 +0800 03:55）。
  - SA-017 切分支條件之一的「合入 main」已成立。但 backlog 的 SA-017 仍為 In Progress，請 lead 核對台帳。
  - SA-050 只合入第 1 批，屬分批任務。依 PM 規定，切分支前須先通知 PM，由 PM 把未做的批次拆成新代號，否則會擋 v0.12.0 正式版。
- **v0.11.0**：picks=1（`6bcef2b`，D-093），`skipped=4`（SA-047、D-243、SA-317、SA-017）。SA-017 的略過屬預期，它在 v0.11.0 切點之後才合入。
- **dry-check**：`RELEASE SKIP v0.11.0 距 v0.11.0-rc.3 未滿 120 分鐘（還要 40 分鐘）`。仍由 rc 同意閘門阻擋 rc.4（見前次紀錄），rel-pm 不啟動。
- **切分支條件**：SA-017 ✅（已合入 main）；SA-303（In Progress，無 PR）、D-187（#804 OPEN，In Progress）、切點紀錄漏列修正、分批任務核對仍未完成。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh。

### 複查（rel-pm，2026-12-25 04:26，main@9c476f386）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**（`scripts/release.sh --plan-picks 0.12.0`，唯讀）：`PLAN-PICKS v0.12.0-rc.1 開放線（切分支；切下去即凍結，寫切點紀錄）基底=main@9c476f386`，任務 `D-158 D-222 D-239 D-243 REGRESS-37f7cf48f SA-017 SA-047 SA-050 SA-303 SA-317`，計畫排除無，picks=0、reverts=0、skipped=0。與 03:55 相比，main 由 624e422bc 前進到 9c476f386（#805、#809、D-081 補測單等），v0.12.0 預覽任務清單不變。
- **切分支條件核對**：
  - D-187：PR #804 `gh pr view` 唯讀查詢為 `OPEN`，`mergedAt=null`，未達成。
  - SA-017：PR #797 已於 `624e422bc` 合入（條件成立）；backlog 仍為 In Progress，請 lead 核對台帳。
  - SA-303：backlog In Progress，main 查無 PR 合入紀錄，未達成。
  - 切點紀錄漏列修正（coordinator）與分批任務核對（SA-050 第 1 批已合入，依 PM 規定須拆新代號後才可標記）：未達成。
- **D-158**：程式與台帳不一致（backlog 仍 Pending，程式已隨 #807 合入）未處理，仍列在預覽中。
- **v0.11.0**：picks=1（`6bcef2b`，D-093），skipped=4，沒有變動。rc.4 由 rc 同意閘門阻擋，rel-pm 不啟動、不寫同意檔。
- **版號**：維持 v0.12.0（開放線），不變更。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh；Reply 區未寫「**規劃完成：**」，v0.12.0-rc.1 不切。

### 複查（rel-pm，2026-12-25 04:58，main@f76adbda5）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**（`scripts/release.sh --plan-picks 0.12.0`，唯讀）：`基底=main@f76adbda5`，任務 `D-158 D-222 D-239 D-243 REGRESS-37f7cf48f SA-017 SA-047 SA-050 SA-303 SA-317`，計畫排除無，picks=0、reverts=0、skipped=0。與 04:26 相比，main 由 9c476f386 前進到 f76adbda5（D-081、D-077、D-089、D-094、D-095 等驗收提交），v0.12.0 預覽任務清單不變。
- **切分支條件核對**：
  - D-187：PR #804 `gh pr view` 唯讀查詢為 `OPEN`，`mergedAt=null`，未達成。
  - SA-017：PR #797 已於 `624e422bc` 合入（條件之一成立）；backlog 仍為 In Progress，請 lead 核對台帳。
  - SA-303：backlog In Progress，main 查無 PR 合入紀錄，未達成。
  - 切點紀錄漏列修正：`handoff/RELEASE-cut-tasks-multi-id-coordinator.md` 仍未完成（Reply 僅有 lead 轉達，無 coordinator 完成紀錄），未達成。
  - 分批任務核對：SA-050 的 backlog 為 Redo（2026-12-24 PM 改判 FAIL），第 1 批已合入（#797）；依 PM 規定須拆出未做批次新代號後才可標記，未達成。
- **台帳狀態待 lead 核對**：D-158（Pending，程式已隨 #807 合入）、D-222（Pending，仍在預覽中）、SA-317（In Progress，PR #798 已合入）、D-239（In Progress，PR #798 已合入）、D-243（In Progress）、REGRESS-37f7cf48f（In Progress）。
- **v0.11.0**：picks=1（`6bcef2b`，D-093），skipped=4，沒有變動。rc.4 由 rc 同意閘門阻擋，rel-pm 不啟動。
- **版號**：維持 v0.12.0（開放線），不變更。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh；Reply 區未寫「**規劃完成：**」，v0.12.0-rc.1 不切。

### 複查（rel-pm，2026-12-25 05:29，main@71cc4cb36）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**（`scripts/release.sh --plan-picks 0.12.0`，唯讀）：`基底=main@71cc4cb36`，任務清單與 04:58 相同，計畫排除無，picks=0、reverts=0、skipped=0。
- **切分支條件**（與 04:58 相同，無變化）：
  - D-187：PR #804 `gh pr view` 唯讀為 OPEN，未合入。
  - SA-017：PR #797 已合入（`624e422bc`），backlog 仍為 In Progress，待 lead 核對。
  - SA-303：backlog In Progress，無合入紀錄。
  - 切點紀錄漏列修正：`handoff/RELEASE-cut-tasks-multi-id-coordinator.md` 無 coordinator 完成紀錄，未達成。
  - 分批任務核對：SA-050 為 Redo，第 1 批已合入（#797），須 PM 拆出新代號後才可標記，未達成。
- **D-197 與 PR #810**：D-197 條件 2 依賴 `repeat-d197` CI，PR #810 仍為 OPEN，需使用者合併後手動觸發；不影響 v0.12.0 切分支條件，但 D-197 若要列入正式版，須等該證據。

### 複查（rel-pm，2026-12-25 06:06，main@cabea5524）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**（`scripts/release.sh --plan-picks 0.12.0`，唯讀）：`基底=main@cabea5524`，任務清單與 05:29 相同，計畫排除無，picks=0、reverts=0、skipped=0。main 由 71cc4cb36 前進到 cabea5524（PR #811 合入），預覽不變。
- **切分支條件**（唯讀核對，無變化）：D-187（PR #804 OPEN，In Progress）、SA-017（PR #797 已合入，backlog In Progress，待 lead 核對）、SA-303（In Progress）、切點紀錄漏列修正（未完成）、分批任務核對（SA-050 Redo，第 1 批已合入，待 PM 拆代號）。
- **D-197 與 PR #810**：PR #810 仍為 OPEN，無變化。

### 複查（rel-pm，2026-12-25 06:37，main@d94716231）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**（`scripts/release.sh --plan-picks 0.12.0`，唯讀）：`基底=main@d94716231`，任務清單與 06:06 相同，計畫排除無，picks=0、reverts=0、skipped=0。
- **切分支條件**（唯讀核對，無變化）：D-187（PR #804 OPEN，In Progress）、SA-017（In Progress，PR #797 已合入，待 lead 核對）、SA-303（In Progress）、SA-050（Redo，第 1 批已合入，待 PM 拆代號）、切點紀錄漏列修正（未完成）。
- **PR #810**：仍為 OPEN，無變化。
- **v0.11.0**：picks=1（`6bcef2b`，D-093），skipped=4，沒有變動。
- **版號**：維持 v0.12.0（開放線），不變更。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh；Reply 區未寫「**規劃完成：**」，v0.12.0-rc.1 不切。

### 複查（rel-pm，2026-12-25 07:15，main@341563876）：仍不能標記；預覽有變動
- `plan_done.py` rc=1。
- **v0.12.0 預覽**（`scripts/release.sh --plan-picks 0.12.0`，唯讀）：`基底=main@341563876`，任務由 `D-158 D-222 D-239 D-243 REGRESS-37f7cf48f SA-017 SA-047 SA-050 SA-303 SA-317` 新增 `D-145`，計畫排除無，picks=0、reverts=0、skipped=0。
  - **D-145**：PR #783（`cb9a864fe`）已合入 main，backlog 仍為 In Progress（High，swe-20262386）。與 SA-017 相同，屬程式與台帳不一致，請 lead 核對台帳；D-145 不是切分支條件。
- **切分支條件**：D-187（PR #804 仍為 OPEN，In Progress）、SA-303（In Progress）、SA-050（Redo，第 1 批已合入，待 PM 拆代號）、切點紀錄漏列修正（未完成）。SA-017 台帳待核對，無其他變化。
- **PR #810**：已於 2026-12-24T22:51:37Z 合入 main（`791cf033a`），`repeat-d197` job 已上 main，但 workflow_dispatch 尚無執行紀錄。D-197 條件 2 仍待觸發（不影響 v0.12.0 切分支條件）。
- **v0.11.0**：picks=1（`6bcef2b`，D-093），skipped=4，沒有變動。
- **版號**：維持 v0.12.0（開放線），不變更。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh；Reply 區未寫「**規劃完成：**」，v0.12.0-rc.1 不切。

### 複查（rel-pm，2026-12-25 09:54，main@7f948aa8b）：仍不能標記；D-187 切分支條件失效
- `plan_done.py` rc=1。
- **v0.12.0 預覽**（`scripts/release.sh --plan-picks 0.12.0`，唯讀）：`基底=main@7f948aa8b`，任務清單與 09:23 相同，計畫排除無，picks=0、reverts=0、skipped=0。
- **D-187：切分支條件失效，需重新定義。**
  - PR #804（D-187-swe-20262397）狀態為 **CLOSED**，`mergedAt=null`，2026-12-25T01:27:19Z 關閉（`gh pr view` 唯讀確認）。
  - 依據：lead 於 `handoff/D-187-round-limit-lead.md` 第 7 次退回段裁決「作廢 PR #804 不續做」，理由 (1) 分支落後 main 17 commits 且 UNSTABLE；(2) review FAIL 的 EnterWorktreeTool 問題與 D-284（PR #813）重疊，須等 #813 合入後以新 main 重做；(3) CI 新失敗。
  - 目前沒有取代 PR。D-187 須等 **PR #813（D-284，OPEN，未合入）** 合入後從新 main 重派，因此不能以「#804 合入」判定切分支條件。
  - 請 lead 確認 D-187 的新狀態與歸線（仍歸 v0.12.0，或排除）。本 PM 不自行改 backlog。
- **切分支條件**（更新後）：
  - D-187：PR #804 已作廢，等 PR #813（D-284）合入後重派，未達成。
  - SA-303：In Progress，無合入紀錄，未達成。
  - SA-050：Redo，第 1 批已合入（#797），待 PM 拆代號，未達成。
  - 切點紀錄漏列修正：未完成，未達成。
  - SA-017、D-145：台帳仍為 In Progress，程式已合入，待 lead 核對。
- **v0.11.0**：picks=1（`6bcef2b`，D-093），skipped=4，沒有變動。
- **版號**：維持 v0.12.0（開放線），不變更。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh；Reply 區未寫「**規劃完成：**」，v0.12.0-rc.1 不切。

### 複查（rel-pm，2026-12-25 10:25，main@4baafdaf7）：仍不能標記
- `plan_done.py` rc=1。
- **v0.12.0 預覽**（`scripts/release.sh --plan-picks 0.12.0`，唯讀）：`基底=main@4baafdaf7`，任務清單與 09:54 相同，計畫排除無，picks=0、reverts=0、skipped=0。
- **D-187**：lead 已在 `handoff/D-187-redo-lead.md`（4baafdaf7 自動提交）派出重做，前置為 **PR #813（D-284，OPEN，未合入）**，#813 合入前不派、不開 worktree。切分支條件由「#804 合入」改為「#813 合入後 D-187 重做 PR 合入」，目前未達成。
- **切分支條件**（更新後，未達成）：
  - D-187：等 PR #813 合入，再由 lead 派重做。
  - SA-303：In Progress，無合入紀錄。
  - SA-050：Redo，第 1 批已合入（#797），待 PM 拆代號。
  - 切點紀錄漏列修正：未完成。
  - SA-017、D-145：台帳仍為 In Progress，程式已合入，待 lead 核對。
- **v0.11.0**：picks=1（`6bcef2b`，D-093），skipped=4，沒有變動。
- **版號**：維持 v0.12.0（開放線），不變更。
- **計畫**：版號、排除、略過不變，沒有執行 release-plan.sh；Reply 區未寫「**規劃完成：**」，v0.12.0-rc.1 不切。

### 停止（rel-pm，2026-12-25 10:43）：使用者指示取消版本控管，本計畫即刻停止
- **依據：** 使用者指示「取消版本控管，一律用 Mac 的最新版提供測試」，細節見 `/home/ubuntu/Workspace/oh-my-moda/handoff/PROC-rolling-mac-latest-coordinator.md`。rel-triage 於同日補充指示（見下）。
- **停止範圍（即刻生效）：**
  - v0.12.0 出版規劃：不再做「規劃完成」判定、不再做預覽與切分支條件複查、不再追加複查段。
  - rc 同意檔：rel-pm 不寫、不審；v0.11.0-rc.4 等 rc 同意相關事項一律不再推進。
  - 版本排除、略過、挑選（`release.sh --plan-picks`、`release-plan.sh`）：不再執行。
  - changelog 與正式版標記：不再新增版本段。
- **rel-triage 補充指示（同日）：**
  - `RELEASE-fail-v0.11.0-rc.2` 不再重跑部署段，撤銷 triage 先前請 PM 重跑的要求。
  - `release.sh`、backport、凍結線修正一律不再啟動。
  - 進行中的功能與修正照常。
- **不停止（照做）：** 進行中的功能與修正、驗收判定（ACCEPT 程序）、交接單 Reply 與提交。
- **版號與分支：** v0.12.0 開放線、v0.11.0 候選線的狀態停留在本段停止前的內容，不刪除、不回退已出的 tag 或 release。
- **本停止段不改 backlog、不改 PROC 交接單。** 實作由 coordinator 依 PROC 交接單處理。
- **D-187、SA-050、SA-303 等切分支條件：** 不再以「切分支」為目標，改依 PROC 交接單的新流程處理，由 lead 決定。
