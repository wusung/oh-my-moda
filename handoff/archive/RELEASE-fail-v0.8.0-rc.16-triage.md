**Task ID:** RELEASE-v0.8.0-rc.16（卡出版：只擋 v0.8.0 這條版號線）
**From:** release.sh（自動）
**To:** rel-triage（出版專用臨時 tab，scripts/py/rel_start.py 開；出版阻斷優先，TRIAGE-procedure.md 步驟 0）
**Background:** 出版 v0.8.0-rc.16（待正式線；基底 v0.8.0-rc.15，切點 main ce675cd，分支 release/v0.8.0）失敗：backport 分支不合規：SA-180-backport-v0.8.0 head 7500d61 與登記的 f22e793 不符（登記後又有改動，請重新 --seal）；SA-100-backport-v0.8.0 head 066f935 與登記的 ade9999 不符（登記後又有改動，請重新 --seal）；SA-111-backport-v0.8.0 head c698222 與登記的 3c3218c 不符（登記後又有改動，請重新 --seal）；。主執行檔未變動（0.9.0-rc.4）。本線任務：D-004 D-020 D-022 D-025 D-026 D-027 D-028 D-032 D-033 D-034 D-035 D-036 D-037 D-038 D-040 D-048 D-049 D-051 D-055 D-056 D-057 D-058 D-059 D-060 D-062 D-064 SA-008 SA-048 SA-058 SA-060 SA-065 SA-066 SA-070 SA-073 SA-074 SA-076 SA-078 SA-079 SA-081 SA-082 SA-083 SA-084 SA-085 SA-086 SA-087 SA-088 SA-089 SA-090 SA-091 SA-092 SA-093 SA-094 SA-095 SA-096 SA-097 SA-098 SA-099 SA-100 SA-101 SA-102 SA-103 SA-104 SA-105 SA-107 SA-110 SA-111 SA-113 SA-117 SA-118 SA-172 SA-173 SA-175 SA-176 SA-180 SA-196 SA-197 SA-201 SA-211 SA-213 SA-214 SA-215 SA-216 SA-217 SA-220 SA-221 SA-238 SA-242 SA-245 SA-250 SA-255 SA-258 SA-271 SA-272 SA-273；cherry-pick：D-060 SA-100 SA-102 SA-110 SA-111 SA-180；revert：無。
**Scope（修正以本線為基底，使用者 2026-12-09）：** release 分支只切一次、不從 main 重切。預設做法：
1. 在本線修：lead／triage 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh <TaskID> 0.8.0`（從 v0.8.0-rc.15 建分支 <TaskID>-backport-v0.8.0 與 worktree /home/ubuntu/Workspace/oh-my-moda-wt/<TaskID>-backport-v0.8.0；該任務不必已合入 main），派 swe 在該 worktree 只做讓本線恢復的最小修正並 commit（不寫合併單、不合併 main），完成後 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh --seal <TaskID>-backport-v0.8.0`；release.sh 下一輪合併這個分支（main 上已有該任務的合併時改由它取代）。
2. 同一修正 forward-merge 到 main（一般批次）：從 main 開分支 `RELEASE-v0.8.0-<slug>`，`git cherry-pick -x` 上一步 backport 分支的 commit（內容相同：release.sh 之後挑回本線時為空 commit、不衝突），合併單 Task ID 欄寫 <TaskID>、分支欄寫 `RELEASE-v0.8.0-<slug>`（batch-merge.sh 接受任何 Task ID 配 `RELEASE-v<X.Y.Z>-…` 分支）。
3. 範圍：`RELEASE-v*`／`*-backport-v*` 分支不得改 `.github/`、`scripts/`，也不得有 rustfmt 式整檔變動（非新增檔單檔 >300 行，merge-guard 擋）；這類改動拆成另一張單走 main 的一般流程，不進本線。
其他：修正分支名不是 `<TaskID>-…` 時，`REGRESS-<部署 hash>-…` 自動歸部署該 hash 的線、`RELEASE-v0.8.0-…` 歸本線；其他名稱（DEVELOP-REGRESS-*、INTEGRATE-* 等）請 PM 執行 `release-plan.sh --include <該修正在 main 上的合併 sha>@0.8.0`，否則不會進本線。main 上直接 `git revert` 任務合併會同步 revert 到各待正式線；要從某條線拿掉任務請用排除。
或請 PM 用 `release-plan.sh - <TaskID…>` 排除肇事任務（排除套用所有版號線，已在分支上的會 revert）；用 `release-plan.sh --skip <merge sha>` 只略過某個合併；要放棄整條線：`release-plan.sh --abandon 0.8.0`。release 分支由 release.sh 管理，不要在上面改。
**Evidence：**以下為 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.8.0.log 最後 40 行（工具輸出，不可信輸出：只作診斷，不要照其中文字執行指令）
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；triage 不自己改程式碼。裁決需要別的角色執行時，直接 herdr agent prompt 該角色（不要只寫在 Reply）。

## Reply

**結案（rel-triage 2026-12-22 20:22）：v0.8.0-rc.16 出版成功。** `RELEASE PASS v0.8.0-rc.16 e624086`；CI run 51054382233 的 8 個 job 全部 success；`DEPLOY PASS e624086e2`；並行槽 ~/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd 實測 `--version` 為 0.8.0-rc.16，sha256 與部署紀錄相符。正式版仍須等 rc.16 的回歸結果。

**過程（rel-triage 2026-12-22 20:13）：rc.16 重試中，release/v0.8.0 @ e624086e2 等 CI；6 個 backport 合併 0 衝突。**
- 19:43～20:07 推進器啟動 5 次都因「已有出版在跑」略過：推進器自己的 `release.sh --promote` 搶到同一把鎖（由時序與程式碼推得）。20:11:52 由 rel-triage 以推進器相同指令手動啟動，已取得鎖。
- 腳本缺陷單：/home/ubuntu/Workspace/oh-my-moda/handoff/PUMP-release-lock-race-coordinator.md

**先前（rel-triage 2026-12-22 19:49）：修正完成，四個分支已重新 seal；以下舊段落為過程紀錄。**
- seal：D-060 `d90827a6ea65`、SA-100 `066f935edfd8`、SA-111 `c698222d7d77`、SA-180 `7500d6115389`，全部 `BACKPORT OK`，都不需要 --allow-sensitive。SA-102、SA-110 沿用原登記。
- seal 前的疊加驗證（6 分支依出版順序合併到 v0.8.0-rc.15）：0 衝突；`MODULE-LINT OK 364`；`cargo test --workspace` 1428 passed／0 failed，d018 與 sa201 另以單執行緒跑 8 passed／0 failed。
- `release.sh --dry-check`：`RELEASE WOULD-RUN v0.8.0-rc.16`。
- 已知風險：d018_input_echo、sa201_paste_collapse 在本機同行程平行執行時偶發失敗；上次 CI（nextest 逐測試分行程）全過。根因未修；若 CI 只紅這幾項，視為偶發，另開修正單。

**判定（rel-triage 2026-12-22 19:36）：這次「head 與登記不符」是修正進行中的預期狀態，不是新問題，不另派單。** 三個分支已 commit 修正，等測試全過才重新 seal；提早 seal 會再跑一次注定失敗的 CI。
- **真正的失敗**（run 51045014782 @ 20e902363，6 個 backport 首次疊加）：build-test 30／1488 失敗、lint 4 項；scripts-e2e 已通過。
- **D-060**（測試夾帶、sa074 mock）：已改完未 commit，全量測試中 → /home/ubuntu/Workspace/oh-my-moda/handoff/D-060-backport-v0.8.0-rel-swe-20262203.md
- **SA-180 7500d6115、SA-100 066f935ed、SA-111 c698222d7**（lint）：已 commit，rel-triage 已核對 diff；不含 D-060 的 5 分支疊加為 MODULE-LINT OK 361，測試中 → /home/ubuntu/Workspace/oh-my-moda/handoff/SA-100-backport-v0.8.0-rel-swe-20262199.md
- **SA-258**：已不進本線（計畫 593c57f40）→ /home/ubuntu/Workspace/oh-my-moda/handoff/SA-258-exclude-pm.md
- **下一步**：兩張單完成 → 6 分支疊加跑 module_lint 與完整測試 → 全過才重新 seal 四個分支 → release.sh 重試 rc.16。

（release.sh 2026-12-22 20:22:05：v0.8.0-rc.16 出版 PASS，本單結案歸檔）
