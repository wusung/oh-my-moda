**Task ID:** REGRESS-d34e3b2a8（驗收回歸：已驗收功能在部署 d34e3b2a8 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 d34e3b2a8（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-37f7cf48f.md 中為 PASS 或未列）：D-079 D-086 D-096 D-106 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-013 SA-092 SA-117 SA-212 SA-242 SA-314。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-d34e3b2a8.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-d34e3b2a8-<swe>` 會自動 cherry-pick 到部署 d34e3b2a8 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 判定（rel-triage，2026-12-25）
依 `/home/ubuntu/Workspace/oh-my-moda/handoff/TRIAGE-procedure.md`。報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-d34e3b2a8.md`（FAIL 50）。本單指定 15 項。版本流程已作廢，本單不做版號線路由。

**注意：** 本檔的前一版 Reply（34 行）於 `b2c642be6`（pump 自動提交）被刪除，本次重寫。原因未查證；已在本段記錄，不另行還原。

**共同根因（已由兩張 rel-swe 獨立證實）：** 驗收腳本的版本閘 `NEW` 把部署版號 `0.0.0-main.g<sha>`（`55881222f` 起的 main 佔位版號）判為舊版。證據：`oh-my-moda/tests/acceptance/D-086.sh:105` 與 `D-122.sh:108`，同一行 regex `NEW = m[1]=="0" and (m[2]=="1" or int(m[2])>=11) or int(m[1])>0`，`0.0.0` 得 `NEW=False`。受影響：D-079、D-086、D-094、D-137、D-096（`D-096.sh:113`）、D-122、D-052（`:118` 註解的版本分支），以及需逐檔核對的 D-095（`:24`）。**屬驗收腳本缺陷，產品無回歸。**

| 任務 | 判定 | 處置 |
|---|---|---|
| D-079、D-086、D-094、D-137 | 腳本（版本閘）。產品 `mcp` 工具名已是 `mcp__<server>__<tool>`（`tool/mcp/server_tool.rs:31`），腳本送 generic `mcp` 工具 | 交 qa 改版本閘（見下）。不改產品。 |
| D-096、D-122 | 腳本（版本閘）。D-122 的 `歷史不符` 與 D-096 的 `allow_ok` 皆因 `NEW=False` 走舊版期望；強制 `NEW=True` 的副本 D-122 14/14 PASS | 交 qa。不改產品。 |
| D-106 | 腳本／harness 時長：AC-168-26a 與 26b 合計超過 300 秒上限，38 項皆 PASS | 交 qa 拆分或放寬上限。 |
| SA-212（4） | 腳本：假伺服器未送 `\x04` 結束標示（`ef167fe3d` 起用戶端會等待）；`SA-212.sh:34` | 交 qa 更新假伺服器協議。 |
| SA-117（2b） | **產品缺陷**：受理時間秒精度，同秒排序不穩定。已修，PR #819（commit `83faaa5c7`），**PR 已 MERGED**（`gh pr view 819`）。 | 不需再派。 |
| D-123、SA-092 | 腳本：要求 `X.Y.Z` 或 `X.Y.Z-rc.N`，部署版號不符 | 交 qa。來源 `5510c048e`、`55881222f`。 |
| MAIN-CI-fail-cd682be20296 | 腳本：依 tag `v0.0.0-main.gd34e3b2a8` 查 CI，tag 已停止打 | 交 qa 改依 commit sha 查 CI run。 |
| D-164、SA-013、SA-242、SA-314 | **待查**：`rel-swe-20262442` 上一輪未查根因（見其 Reply）。 | 已續派 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-d34e3b2a8-rel-swe-20262444.md`（`wD:p3AV`，worktree `REGRESS-d34e3b2a8-rel-swe-20262444`）。 |

**派工與結果（rel-swe 名額）：**
- `rel-swe-20262442`（工具面）：完成。結論見其交接單 Reply。產品無回歸，未開 PR。tab 已由推進器關閉。
- `rel-swe-20262443`（worktree／hooks）：完成。PR #819 已合入。其餘四項判為腳本。
- `rel-swe-20262444`：續派中，處理 D-164、SA-013、SA-242、SA-314。結果寫在其交接單 Reply。

**交 qa 的腳本修正（統一清單，不由 triage 改腳本）：**
1. 版本閘：`D-086.sh:105`、`D-122.sh:108`、`D-096.sh:113`、`D-079`、`D-094`、`D-137`、`D-095.sh:24`、`D-052.sh:118`：將 `0.0.0-main.*` 視為當前版本（≥0.11）。
2. `D-123`、`SA-092`：驗收腳本接受 main 版號格式。
3. `MAIN-CI-fail-cd682be20296`：改依 commit sha 查 CI run。
4. `D-106`：AC-168-26a／26b 拆分或放寬。
5. `SA-212.sh:34`：假伺服器每則回覆後寫 `\x04\n`。
6. D-164、SA-013、SA-242、SA-314：待 rel-swe-20262444 結論。

**狀態：**
- qa 修腳本尚未送出：目前沒有可用的 qa 分頁（`wD:p38R` 屬他人任務）。需推進器或 coordinator 指定 qa 分頁。
- D-180（7e、7f）的 PR #806 仍 OPEN，不在本單範圍。
- 報告中其餘未列 FAIL（D-044、D-081-ext、D-084、D-089-moda-ui、D-095-supp、D-105、D-114、D-194、D-218、D-227、SA-063、SA-067、SA-083、SA-087 等）不在本單範圍，需另開單。D-114、D-227 已由 PM 改 Redo。
