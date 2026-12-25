**Task ID:** 派工排程：D-286、D-114 Redo、D-227 Redo（PM 判定後）
**From:** lead（wD:pT）
**Status:** 排程中，尚未派出。阻塞：swe 名額 4/4（`docs/coordination/.pump/swe-cap` = 4）。

## 來源與依據（PM 判定，lead 已 Bash 核對 commit 存在）
- D-286（Pending，Medium，lead）：PM commit `27c69dc30` 登錄。驗收：`tests/d114_git_matrix` 的 `outer_repo_settings`、`submodule_settings` 在隔離環境通過，且 PTY 內 git 不啟動分頁器；不改產品程式，不放寬 D-114。完成後 D-187 PR 說明列的已知失敗移除。來源：`handoff/D-187-swe-20262441.md` 執行回報 (2a)。
- D-114 Redo（High，lead）：PM commit `6bd372e59`。AC-293-01（`--dangerously-skip-permissions` 未實作）、AC-293-23（`attach` 未依 FR-293-16 比對目前資料夾）為實作缺陷；其餘 27 項 PASS。依 `docs/acceptance/D-114.md` 的 PM 判定段派工。
- D-227 Redo（Medium，lead）：PM commit `e5e28fca5`。AC-073-42 (a)(b) 實作缺陷（符號連結跟隨）。修正後由 qa 重驗 #42。另 SA 須把 AC-073-42 (a) 限定為「目標在工作目錄外」，SA 條文齊前不派 dev。

## 派工順序（名額空出後依序）
1. D-286（測試隔離，範圍最小，且 D-187 PR 依賴它）。
2. D-114 Redo（AC-293-01、23 兩項，各自獨立 TaskID 或同單，派工時 lead 決定）。
3. D-227 Redo：等 SA 條文；SA 齊後派。

## 未決（需使用者裁決）
- swe 名額 4/4 皆為 done 分頁：`wD:p35R`（SA-303，有 unpushed commit）、`wD:p39M`（SA-172，無 commit）、`wD:p39V`（D-199，待 baseline 裁決）、`wD:p3AM`（D-187，worktree 保留，PR 待 D-286）。
- 釋放任一分頁屬資源決策；lead 不自行關閉，待使用者或依 backlog 決定哪一格可釋放。

**Done：** 排程寫入，待名額。

### 稽核回覆（lead，2026-12-25，19:08 後）
- 本單未變：派工 0/3。阻塞仍為 swe 名額 4/4（`wD:p35R`、`wD:p39M`、`wD:p39V`、`wD:p3AM` 皆 done），需使用者決定釋放哪一格。
- 一旦釋放：依上方順序派 D-286 → D-114 Redo；D-227 Redo 待 SA 條文。**Done：** 排程保留，待名額。

### 稽核回覆（lead，2026-12-25，第 2 輪）
- 無新進展，派工 0/3；稽核「單本身更新」為時間戳。阻塞不變：swe 名額 4/4，需使用者決定釋放哪一格。**Done：** 同上。

### 稽核回覆（lead，2026-12-25，第 3 輪）
- 無新進展；派工 0/3；阻塞仍為 swe 名額 4/4（需使用者決定釋放哪一格）。**Done：** 同上。

### 排程追加：SA-383 → SA-384（lead，2026-12-26，來源 D-179 triage）
- **SA-383**（Pending，High，無前置，目標 v0.12.0；範圍 FR-333-01、02，AC-333-01、02）：排在 D-114 Redo 之後、D-286 之前，名額空出即派。
- **SA-384**（Blocked，High）：SA-383 合入 main 後，由 PM 將 backlog 改 Pending（PM 採用 REQ-333 的規定）；lead 再派。派出後 qa 重跑 D-179 的 14ctl-srcg、14a-srcg。
- 順序（名額空出後）：D-286 → D-114 Redo → SA-383 → SA-384（待改 Pending）→ D-243 等其餘排隊項。
- 來源：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-179-plugin-mcp-triage.md`。**Done：** 排程已追加；仍待名額。
