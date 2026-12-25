**Task ID:** REGRESS-d34e3b2a8（驗收回歸：已驗收功能在部署 d34e3b2a8 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 d34e3b2a8（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-37f7cf48f.md 中為 PASS 或未列）：D-079 D-086 D-096 D-106 D-122 D-123 D-137 MAIN-CI-fail-cd682be20296 SA-013 SA-092 SA-117 SA-212 SA-242 SA-314。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-d34e3b2a8.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-d34e3b2a8-<swe>` 會自動 cherry-pick 到部署 d34e3b2a8 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 判定（rel-triage，2026-12-25）
依 `/home/ubuntu/Workspace/oh-my-moda/handoff/TRIAGE-procedure.md`。報告：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-d34e3b2a8.md`（FAIL 50）。本單指定 15 項。版本流程已作廢，本單不做版號線路由。

| 任務 | 判定 | 處置 |
|---|---|---|
| D-079、D-086、D-137、D-094、D-164、SA-013、SA-242、SA-314 | **疑似產品缺陷（工具面）**：`mcp`／`write`／`read` 在 -p 與子代理被判 disabled；tools 清單缺 bash 等 | 派 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-d34e3b2a8-rel-swe-20262442.md`（rel-swe-20262442，`wD:p3AQ`）。疑似來源 `3f882691f`（SA-017）與 D-284 `899cdbddd`／`293903f52`，待 bisect 證實。 |
| D-096、D-106、D-122、SA-212、SA-117 | **疑似產品缺陷（worktree／hooks／互動）**：D-284 改執行單元目錄後，safe-mode hooks 為空、sessionRecap 歷史不符、指令往返逾時、清單輸出異常 | 派 `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-d34e3b2a8-rel-swe-20262443.md`（rel-swe-20262443，`wD:p3AR`）。疑似來源 D-284 `40c83b834`、`0107ebb7b`、`554d48721`、`748663283`。 |
| D-123、SA-092 | **腳本缺陷**：驗收腳本要求受測版號為 `X.Y.Z` 或 `X.Y.Z-rc.N`，部署版號 `0.0.0-main.gd34e3b2a8` 不符，ValueError | 交 qa 改腳本（不改產品）。來源：main 的 `5510c048e`（regress --line 正規化為 X.Y.Z）與 `55881222f`（regress 改用 commit 祖先）。qa 需改腳本接受 main 版號格式。 |
| MAIN-CI-fail-cd682be20296 | **腳本缺陷**：驗收依 tag `v0.0.0-main.gd34e3b2a8` 找 CI run，tag 不存在（已停止打 tag） | 交 qa 改為依 commit sha 查 CI run。不派 swe。 |

**依據（報告原文）：**
- D-079 `No such tool available: mcp. mcp is disabled for this session`；D-086 同；D-137 `2d 下一次 -p 載入：...mcp is disabled`；D-164 `write is disabled for this session`。
- SA-013 `rc=2 bash=未執行 tools= / Agent,...,read,...,write`；SA-242 `read 工具內容與預期不符`；SA-314 `模型請求數=2 存檔數=0`。
- D-096 `--safe-mode：hooks []`，對照一般模式 `hooks ['local', 'project', 'user']`。
- D-122 `歷史不符`、`/config 輸出被拆行`。
- SA-117 `2b 清單輸出異常：ommd accept-program`；SA-212 `4 命令往返失敗（rc=124）`。
- D-123、SA-092 `受測版號 0.0.0-main.gd34e3b2a8 不是 X.Y.Z 或 X.Y.Z-rc.N`。

**未在本單範圍、報告中仍 FAIL 的項目（不由本單處理）：** D-044、D-081-ext、D-084、D-089-moda-ui、D-095-supp、D-105、D-114、D-194、D-218、D-227、D-180（7e、7f，PR #806 仍 OPEN，尚未合入 main）、SA-063、SA-067、SA-083、SA-087 等。其中 D-114、D-227 已由 PM 判為實作缺陷並改 Redo（`6bd372e59`、`e5e28fca5`），屬 backlog Redo，不走本單。其餘需另開 triage 單或由 qa 確認。

**狀態：**
- 已派工 2 單（rel-swe 名額 0/2 → 2/2）。兩個 worktree 從 main `db2b63bc2` 建立。
- qa 腳本修正（D-123、SA-092、MAIN-CI-fail-cd682be20296）尚未派送：目前 qa 分頁不存在，需推進器或 coordinator 指定。
- 無 commit、無 PR（由 rel-swe 完成後開）。

### 報告入庫（lead，2026-12-25）
- 未追蹤檔 `oh-my-moda/docs/bootstrap/regress-d34e3b2a8.md` 已由 lead 入庫：commit `64db2ab79`（只含該路徑，1316 行），與 `regress-00c66170a.md`、`regress-37f7cf48f.md` 同格式。
- 本單引用的報告路徑現已在 main 內，可追溯。根因判定與 rel-swe 派工不變。

### 平台合入核對（lead，2026-12-25）
- PR #819 合入：merge `a72de298b`（分支 `REGRESS-d34e3b2a8-rel-swe-20262443`）；收尾報告 `d43e76d12`（`docs/test-reports/REGRESS-d34e3b2a8.md`、`docs/qa/REGRESS-d34e3b2a8.md`）。`git merge-base --is-ancestor` 核對兩者皆在 main 內。
- lead 入庫的 `docs/bootstrap/regress-d34e3b2a8.md`（`64db2ab79`）為另一份副本，保留不刪。
- 另一 worktree `REGRESS-d34e3b2a8-rel-swe-20262442`（分支 `REGRESS-d34e3b2a8-rel-swe-20262442`，db2b63bc2）屬不同分支，lead 不處置。
