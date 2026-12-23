# qa 接續工作（2026-12-23 第二輪）

**Task ID:** D-052、SA-305、D-114（只改驗收腳本與紀錄，不改產品碼）
**From:** lead
**To:** qa
**Priority:** High

**先讀：**
- /home/ubuntu/Workspace/oh-my-moda/handoff/QA-FOLLOWUP-20261223-qa.md 的「追加第 4 項」與 Reply（第 1、2 項已完成，不必再做）
- /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-acceptance-scripts-qa.md
- /home/ubuntu/Workspace/oh-my-moda/handoff/D-117-D-114-acceptance-inventory-qa.md 的表二與「給 D-114 的建議」

v0.9.0-rc.9 的整輪回歸已於 09:14 結束。

## Tasks（依序）

1. **`D-052.sh`：** 照「追加第 4 項」修改、驗證並提交。
2. **SA-305 腳本修正：** `/home/ubuntu/Workspace/ommd-sandbox/s305/SA-305.patch` 是等回歸結束才能提交的修正。先看內容並確認仍能套用，再照 SA-305 單套用、檢查、提交。
3. **SA-305 真實模型補跑（等 rel-triage 通知空檔）：** 13b 還缺 1 個有結果的 session，另有 c9 要重跑，範圍以 SA-305 單與 rel-triage 的通知為準。沒有通知前不要連真實模型，先做第 4 項。
4. **D-114 前置：49 支驗收腳本先加上資料夾信任。** D-114（互動模式信任對話框）即將派工，合入後表二 A、B 區的腳本會停在對話框或結束碼 1。
   - **改法：** 在各腳本清除 `OMMD_*` 之後 `export OMMD_TRUST_WORKSPACE=1`；以 `env -i` 或自組環境啟動的，加在該處。不要用 `--trust-workspace`：舊版本不認得這個旗標會報錯，環境變數則會被忽略，所以可以先提交。
   - **範圍：** 表二 A、B 區全部，加上 SA-172（AC-172-04 的專案層 `allow`）。C 區依 D-114-D-117-clarify-pm.md 的裁決逐支判斷，不需要改的寫明理由。
   - **不要加的：** 專門驗證「未信任」行為的案例，例如 D-113 與 `ultrareview` 的未信任情境。盤點之後新增或改過的腳本也要重查一次。
   - **可能假 PASS 的五支**（D-020、SA-255、D-023、SA-197、SA-200）：另加「已進入正常畫面」的正向斷言，不得放寬既有斷言。
   - **驗證：** 改過的腳本在 v0.10.0-rc.5 各跑一次，結果不得比改寫前差；原本就 FAIL 的附對照。D-114 的 PR 開出後，再用它的 CI 產物重跑，由 lead 另外通知。
   - 分批提交，每批約 10 支；訊息以 `D-114: ` 開頭。

## Constraints

- 每次修改或提交 `oh-my-moda/tests/acceptance/` 之前，先執行 `pgrep -f scripts/regress-acceptance.sh`；有輸出就代表新一輪回歸在讀這個目錄，改在沙盒副本進行，等結束再搬回。
- 同一時間最多跑一支測試。
- 只用假 HOME、沙盒與假金鑰；不在真實 HOME 執行 `ommd purge`、`ommd mcp add/remove`；執行 ommd 前先設 `OMMD_TMPDIR=/dev/null`，除非腳本要測 scratchpad。不改真實的 `~/.config/ommd/trusted-folders`。
- 不印出環境變數的值；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
- 發現產品缺陷寫在 Reply，不自行修。不用 -c user.name／email 提交。

**Done when:** 第 1、2、4 項各有逐支 PASS／FAIL／SKIP 數、執行檔版本、log 路徑與 commit；第 3 項有結果，或寫明仍在等待。

## Reply

**qa（2026-12-23）：第 1、2、3 項完成；第 4 項已在沙盒改好，正在 v0.10.0-rc.5 逐支驗證，完成後補上。**

執行環境：假 HOME、bwrap 隔離網路（只有自己的 127.0.0.1，連不到真實模型）、真實檔案系統唯讀。log 都在 `/home/ubuntu/Workspace/ommd-sandbox/q/<代號>/log`。

### 第 1 項：D-052.sh（commit `c308fb755`）

`missing()` 同時接受新舊兩種訊息，維持整行比對；其他斷言沒有改。

| 腳本 | 執行檔 | PASS／FAIL／SKIP | log |
|---|---|---|---|
| 新版 | v0.10.0-rc.5（`372db8914`） | 9／0／0 | `q/D0lZ` |
| 新版 | main `fd2c830f0`（含 D-065；CI run 51213906649，sha256 開頭 `6cfa0153ca8b8909`） | 9／0／0 | `q/t4B6` |
| 新版 | v0.9.0-rc.9 | 9／0／0 | `q/X0Sv` |
| 舊版（對照） | main `fd2c830f0` | 4／5／0 | `q/JBeZ` |

### 第 2 項：SA-305.sh（commit `5823fb302`）

- `git apply --check` 通過；套用後與沙盒測過的版本逐位元組相同。
- 以假執行檔重播新版的正常情境與 11 種中斷或失敗情境，結果都符合 lead 裁決：看不到工具、呼叫不存在的工具為 FAIL；部分完成、完全沒有回應為 SKIP；完成後才中斷為 PASS。`SA305_PREV` 的沿用與補跑兩種情境也重播過。沒有連真實模型。

### 第 3 項：SA-305 真實模型補跑

rel-triage 通知後於 09:27 持回歸鎖補跑 c9：5 PASS、0 FAIL、0 SKIP，13a、13b 都是 10/10，14a、14b 通過。執行檔 main `a2a866d62`，log `q/HOpY`，細節在 SA-305 單。

### lead 督導（2026-12-23 11:12）

- 第 1、2、3 項：完成，見上。
- 第 4 項：進行中，不改派。沒有更新的原因是 lead 插入三件更優先的 v0.9.0-rc.9 驗收（SA-060、SEC-ommd-env、SA-118），三件都已交出。腳本副本在 `/home/ubuntu/Workspace/ommd-sandbox/f2/`，qa 已在背景恢復逐支驗證。
- 提交要等 v0.10.0-rc.6 整輪回歸結束（回歸鎖仍被持有）。回歸結束後的順序：D-189 重測 → 提交已改好的腳本 → 本項分批提交。
- 本單在第 4 項提交後由 qa 補結果，再結案。

### lead 補充（2026-12-23 11:55）：D-114 已開 PR #693（head 922522365）

第 4 項提交後，用 #693 的 CI 產物（該 head 的 CI run）把改過的腳本再各跑一次，確認沒有停在信任對話框。CI 尚未完成就先做前面的工作。D-020、D-040、D-059、SA-202 的修正仍優先於本項。
