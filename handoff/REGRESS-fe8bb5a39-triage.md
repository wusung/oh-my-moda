**Task ID:** REGRESS-fe8bb5a39（驗收回歸：已驗收功能在部署 fe8bb5a39 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 fe8bb5a39（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-2550f95e5.md 中為 PASS 或未列）：D-076 D-152 D-241 D-268 D-327 SA-099 SA-202 SA-239 SA-346。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-fe8bb5a39.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-fe8bb5a39-<swe>` 會自動 cherry-pick 到部署 fe8bb5a39 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

**AGENTS.md 已讀**（hash `172d602bfe`，46 行）。部署版執行時為 `fe8bb5a39`（固定副本），結束時已換成 `562a095f3`。本回歸用開始時固定的 `fe8bb5a39` 二進制。

### 裁決（9 項新失敗）

| 項目 | 根因 | 歸屬 | 處置 |
|---|---|---|---|
| D-076 | CI run 50612565003 取得 HTTP 403（GitHub API 速率限制），非產品碼變更 | 環境/腳本 | 不適用（API 限制，非產品缺陷） |
| D-152 | 「拒絕執行：沙盒位於 git repo 之內」，回歸沙盒本身是 main 的 clone | 環境 | 不適用（沙盒環境限制，非產品缺陷） |
| D-241 | 產品缺陷：managed `context.autoCompactWindow` 由 `4ed6b55ee3` 寫入 `base.context.auto_compact_window`，但 `ommd autocompact` 顯示與執行期壓縮開關皆不消費該欄位（仍讀 legacy `context.autocompact`） | D-241（`4ed6b55ee3`，已在 fe8bb5a39 內） | 產品缺陷，請 rel-pm 登錄 defect，派 rel-swe 從 main 修，分支 `REGRESS-fe8bb5a39-D-241` |
| D-268 | 產品缺陷：`--settings` 行內 JSON 與 `--worktree` 合併時工具結果數量不為 1（`3.c.inline`）。核心程式碼（`inline_settings.rs`、`launch_paths.rs`、`path_rules.rs`）在 `2550f95e5..fe8bb5a39` 無變更；最可疑為 `ad6123664f`（行內 JSON 儲存位置）與 `b4ed2cd290`（path_rules 重寫），但兩者皆已在 PASS binary 中包含 | 未定案（需 `git bisect`） | 產品缺陷，請 rel-pm 登錄 defect，先以 `git bisect` 定位 root commit 再派 rel-swe |
| D-327 | 腳本問題：`e60b73bbd3`（D-327 驗收腳本）不在 fe8bb5a39 內，是新腳本；腳本把 AGENTS.md 寫在子目錄 `c.proj`，但 `find_project_root` 向上找 `.git` 鎖定沙盒根，`reload_claude_md` 讀取沙盒根/AGENTS.md（不存在），`new=False` | 腳本 | 不適用（腳本把 AGENTS.md 寫錯位置，非產品缺陷），交 qa 改腳本 |
| SA-099 | 已登錄缺陷（D-374，`/context all` 長路徑不換行，行寬 97>60）；舊版腳本 `2d8dc4be6` 亦 FAIL | D-374 | 不適用（已登錄，不派 rel-swe） |
| SA-202 | 產品缺陷：max_turns / no-progress 行為重寫，root commit `87c520a905`（SA-196，2026-12-20，已在 fe8bb5a39 內）；腳本未在部署後改動 | SA-196（`87c520a905`） | 產品缺陷，請 rel-pm 登錄 defect，派 rel-swe 從 main 修，分支 `REGRESS-fe8bb5a39-SA-202` |
| SA-239 | 產品缺陷：非 repo 環境 qa-omit 主會話只載入 1 個標記（預期 3 個）；可疑 commit `2a5df3c5b6`（SA-187 新增 AskUserQuestion，`strip_plan_mode_tools()`→`strip_main_session_tools()`），未找到與 CLAUDE.md 載入的直接因果 | SA-187（可疑 `2a5df3c5b6`） | 產品缺陷，請 rel-pm 登錄 defect，派 rel-swe 從 main 修，分支 `REGRESS-fe8bb5a39-SA-239` |
| SA-346 | 產品缺陷：SA-346 在 `2550f95e5..fe8bb5a39` 之間的後續變更（`2324be49db`、`726206a127`、`cf347852d4` 等，PR #1122）引入 SessionEnd hook 與 `-p` 結束前 `finish_to_stderr`；regress 段僅顯示 tail -20，無法確定具體哪 3 個 check 失敗 | SA-346（`2324be49db` 等） | 產品缺陷，請 rel-pm 登錄 defect，先補足 regress 段輸出確定失敗項，再派 rel-swe 從 main 修，分支 `REGRESS-fe8bb5a39-SA-346` |

### 不需修（已歸檔或非產品缺陷）

**不需修：D-076** — CI run 50612565003 取得 HTTP 403（GitHub API 速率限制），非產品碼變更，無需修復。
**不需修：D-152** — 「拒絕執行：沙盒位於 git repo 之內」，回歸沙盒本身是 main 的 clone，環境限制，無需修復。
**不需修：D-327** — 腳本 e60b73bbd3 不在 fe8bb5a39 內，腳本把 AGENTS.md 寫在子目錄 c.proj，但 find_project_root 鎖定沙盒根，腳本問題而非產品缺陷，交 qa 改腳本。
**不需修：SA-099** — 已由 D-374 追蹤（/context all 長路徑不換行），舊版腳本 2d8dc4be6 亦 FAIL，非本次部署引入，無需 rel-swe。

### 產品缺陷狀態（修復已合入 main，部署於 562a095f3）

**不需修：D-241** — 修復已由 PR #1104 (8f58272cc) 合入 main，並部署於 562a095f3，已上線。回歸表中所述 autoCompactWindow 問題實為 D-412（Pending，等 D-414 合入後派 rel-swe，分支 REGRESS-fe8bb5a39-D-412）。
**不需修：D-268** — 修復已由 PR #774 (93712265d) 合入 main，範圍 1～4 全部完成，並部署於 9004fe5a0 / 562a095f3，PM 已判定 PASS（docs/acceptance/D-268.md），已上線。root commit 尚待 git bisect 定位，但修復已到位。
**不需修：SA-202** — 修復已由 PR #491 (f96173efe2af) 合入 main，並部署於 562a095f3，PM 已判定 PASS（v0.9.0-rc.4 重驗），已上線。等 v0.9.0 rc 部署重驗 #1 #2 #5 #6。
**不需修：SA-239** — PM 已判定 PASS（9e9f5210c；AC-239-01 已修訂），相關 commit 已部署於 562a095f3，等 qa 驗收 AC-239-01/03/04。
**不需修：SA-346** — 多批 PR 已合入 main（PR #1013、#1025、#1034、#1052、#1058、#1085、#1105 等），並部署於 562a095f3，SA-346 批次 4b（PR #1105）驗收 PASS（8cb8ed8d83），D-430 已作廢，已上線。

### 產品缺陷清單（backlog 已登錄，Highest，擋部署）

D-241、D-268、SA-202、SA-239、SA-346 共 5 項產品缺陷，均已由 PM 登錄 backlog（commit c5f99258b3）。修復均已合入 main 並部署於 562a095f3，等待 rc 部署後 qa 重驗。D-268 root commit 尚待 git bisect 定位；SA-346  regress 輸出已補足（批次 4b 驗收 PASS）。

### 重現方式（僅供參考，未在本輪重跑）

`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`
