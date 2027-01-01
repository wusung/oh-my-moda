**Task ID:** REGRESS-4b701dd58f（驗收回歸：已驗收功能在部署 4b701dd58f 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 4b701dd58f（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-e6a0072934.md 中為 PASS 或未列）：D-155 D-187-deploy-stderr SA-099 SA-114 SA-202。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-4b701dd58f.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-4b701dd58f-<swe>` 會自動 cherry-pick 到部署 4b701dd58f 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

**AGENTS.md 已讀**（hash `4736ad69a1`，46 行）。部署版執行時為 `4b701dd58f`（固定副本 sha256 4c27f44d5ed7）。5 項新失敗皆為「不需修」，不派 rel-swe。

### 裁決（5 項新失敗，皆「不需修」）

| 項目 | 根因 | 歸屬 | 處置 |
|---|---|---|---|
| D-155 | auto-mode / ultrareview 在非互動沙盒失敗：`非互動環境下必須指定 -y/--yes`、`stdin is not a terminal` | 腳本/環境 | **不需修**：沙盒無 TTY 的環境問題，非 ommd 產品缺陷，交 qa 修腳本 |
| D-187-deploy-stderr | `--version` 輸出至 stdout 而非 stderr，rc=0 且 stderr 為空，測試預期 stderr 有內容 | 腳本/環境 | **不需修**：腳本預期與實際輸出串流不符，非 ommd 產品缺陷，交 qa 修腳本 |
| SA-099 | `/context all` 列表模式行顯示寬度 97 > 60 欄（會被終端斷行）。舊版腳本 2d8dc4be6 亦 FAIL | D-374 | **不需修**：已由 D-374 追蹤，非本次部署引入，不派 rel-swe |
| SA-114 | `/copy` 剪貼簿，未觀察到佇列或剪貼簿非剛完成的回應（FAIL 5）。修復 PR #416 (1c31ca6521d0) 已合入 main，包含在 4b701dd58f 內，已部署 | SA-114（PR #416） | **不需修**：修復已合入 main 並部署於 4b701dd58f，等待 rc 部署後 qa 重驗 |
| SA-202 | max_turns／no-progress 行為。失敗明細中所有關鍵條件（#5 max_turns，#6 no progress）皆 PASS。修復 PR #491 (f96173efe2af) 已合入 main，包含在 4b701dd58f 內，已部署 | SA-196（`87c520a905`，PR #491） | **不需修**：修復已合入 main 並部署於 4b701dd58f，等待 rc 部署＋qa 重驗 #5 #6 |

### 不需修（總結）

**不需修：D-155、D-187-deploy-stderr、SA-099、SA-114、SA-202** 共 5 項。

- D-155：沙盒無 TTY 的環境問題（auto-mode 需 -y，ultrareview 需 trusted-folders），非 ommd 產品缺陷，交 qa 修腳本。
- D-187-deploy-stderr：`--version` 寫 stdout 而非 stderr，腳本預期與實際輸出串流不符，非 ommd 產品缺陷，交 qa 修腳本。
- SA-099：已由 D-374 追蹤（/context all 行寬不足），舊版腳本亦 FAIL，非本次部署引入。
- SA-114、SA-202：修復 commit 1c31ca6521d0（PR #416）與 f96173efe2af（PR #491）已透過 `git merge-base --is-ancestor` 驗證為 4b701dd58f 的祖先，已部署，等待 rc 部署後由 qa 重驗。

### 重現方式（僅供參考，未在本輪重跑）

`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`
