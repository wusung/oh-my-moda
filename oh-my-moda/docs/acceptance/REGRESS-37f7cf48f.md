# REGRESS-37f7cf48f（驗收回歸：部署 37f7cf48f 後新出現的 FAIL；報告 docs/bootstrap/regress-37f7cf48f.md；範圍：handoff/REGRESS-37f7cf48f-qa-scripts.md 的 15 支＋D-036）

## rc.2 重跑

- 日期：2026-12-24 23:19–23:23（qa）
- 執行檔：`0.11.0-rc.2 (oh my jet)`，部署 97f7a6dd2；pin 副本 `/home/ubuntu/Workspace/ommd-sandbox/regress-rc2/pin/ommd`，sha256 `6e92996c4c3a5aa96a9097acb8087a96f322e5810cb612ffc7c72d6af2d2e3f1`（與 `~/.cargo/bin/ommd` 相同）。
- 方式：每支腳本以 `python3 -I scripts/py/moda_env.py bash <腳本> <沙盒> ommd` 執行，`MODA_ENV_CHILD_HOME` 指向各腳本專屬的假 HOME；PATH 前置 pin 副本。沙盒 `/home/ubuntu/Workspace/ommd-sandbox/20261224-225854`（main 新建）。腳本未修改（依派工只重跑）。
- 負載：執行期間 load average 約 28–40（高負載）；SA-090 首次 FAIL 為 `-p` 逾時，見下。
- 逐支 log：`/home/ubuntu/Workspace/ommd-sandbox/regress-rc2/logs/<ID>.log`；摘要 `/home/ubuntu/Workspace/ommd-sandbox/regress-rc2/summary.txt`。

| 腳本 | rc | PASS | FAIL | SKIP | 真實輸出摘要（FAIL／SKIP） |
|---|---|---|---|---|---|
| D-164（含 3m） | 0 | 41 | 0 | 0 | 3m：`write 循環連結（無法解析，不豁免） → -p：外部檔不變，is_error=True；互動：有詢問，外部檔不變，is_error=True` |
| D-058 | 0 | 18 | 0 | 0 | — |
| SA-254 | 0 | 18 | 0 | 0 | — |
| D-009 | 0 | 4 | 0 | 2 | SKIP 1、2：`cargo check／cargo test：沙盒不放行本地編譯（cargo-gate），CI 最終判定` |
| D-070 | 0 | 11 | 0 | 0 | — |
| D-082 | 0 | 6 | 0 | 0 | — |
| SA-209 | 0 | 12 | 0 | 1 | SKIP 1：`無 gh／無法查 CI run 51072804720（環境限制）` |
| D-052 | 0 | 9 | 0 | 0 | — |
| D-180 | 1 | 45 | 2 | 0 | `FAIL 7e 進入 worktree：None`、`FAIL 7f 移除 worktree：None`（自動模式下未擷取到提示，見下） |
| SA-008 | 0 | 7 | 0 | 0 | — |
| SA-060 | 0 | 31 | 0 | 0 | — |
| SA-090 | 1 | 3 | 1 | 0 | 首次：`FAIL 3 setup-token exit 0、token 檔=y、-p exit 124`（逾時）；**同腳本單獨重跑（load 約 38）：rc=0、4 PASS、0 FAIL** |
| SA-095 | 0 | 6 | 0 | 0 | — |
| SA-103 | 0 | 6 | 0 | 0 | — |
| D-036 | 1 | 8 | 6 | 1 | `FAIL 1b`（MCP server 未收到 tools/call 或 resources/read）、`1e`（spawn=1、tools/call=0）、`2`（echo／res／boom 皆 0）、`1d`（存活判定失敗）、`1c`（交握逾時 3000 ms）、`5`（回覆或 server 紀錄不符）；SKIP 4：原始碼證據 |

## 判讀

- **D-164（含第 3m 項）全數 PASS**：3m 涵蓋 `-p` 與互動兩種模式，PR #795（0cc3eb8b5）修正的「無法解析的寫入回到詢問流程，-p 仍拒絕」路徑在 rc.2 成立。
- **D-058、SA-254、D-009、D-070、D-082、SA-209、D-052、SA-008、SA-060、SA-095、SA-103**：無 FAIL。D-009、SA-209 的 SKIP 為環境限制（cargo-gate、無法查 CI）。
- **SA-090**：首次逾時（exit 124）發生在負載約 30–40；單獨重跑 4 項全數 PASS。判定為負載造成的逾時，不是產品回歸；但首次結果仍記為 FAIL，由 rel-pm 判定是否採信重跑。
- **D-180 7e、7f**：worktree 進入／移除在自動模式未擷取到提示（`None`）。triage 已註明此兩項期望值待 PM Q3 裁決後改寫；本次未改腳本，故 FAIL 仍成立，歸屬待 PM。
- **D-036（6 FAIL）**：MCP 相關（tools/call 未送達、spawn 與 tools/call 次數不符、交握逾時 3000 ms）。triage 判為產品回歸，由 rel-swe-20262395 處理。本次未修，記錄於此。注意：交握逾時出現在高負載下，可能與負載相關，需低負載重跑才能區分。

## 未完成與限制

- D-036 與 D-180 7e、7f 的判定歸屬屬 PM／swe，qa 不判定。
- D-036 與 SA-090 未在低負載重跑（執行期間負載未降到 12 以下）。
- 腳本修正已在 main（3d9bf9e76「驗收腳本修正 8 支」、8ea2f0ef0「後 5 支」），本次以 main 上的腳本原樣重跑。

QA 實測：本段為重跑記錄，判定待 rel-pm。

## PM 判定（rc.2 重跑，2026-12-24 23:2x，rel-pm）

**結論：未通過，REGRESS-37f7cf48f 維持 In Progress。** 不標 Done。

- 通過：D-164（含 3m，41／41）是 0cc3eb8 修正的主要驗證，rc.2 上 `-p` 與互動兩種模式都成立；其餘 D-058、SA-254、D-070、D-082、SA-209、D-052、SA-008、SA-060、SA-095、SA-103、D-009 無 FAIL。
- **D-036（6 FAIL）不採信，視為新回歸。** MCP 的 tools/call 未送達、交握逾時、spawn 次數不符。是否與 0cc3eb8 有關未確定，但 rc.2 才是驗證載體，這些失敗就是本次回歸判定的結果。依回歸流程由 rel-triage 歸屬；rel-swe-20262395 處理中，修好後需以低負載重跑。
- **D-180 7e、7f**：自動模式未擷取到提示，期望值待 PM Q3 裁決後才能判定。本次不判 PASS，也不視為回歸；Q3 裁決前保持待判。
- **SA-090 首次 `-p` 逾時（exit 124）**：不採信單獨重跑作為替代。依 qa 記錄，首次與重跑都在負載 30～40 下執行，重跑 4/4 PASS 不能證明首次逾時不是產品問題。需在負載低於核心數（12）時重跑一次，結果才能用來判定。
- **D-036 與 SA-090 皆未在低負載重跑**，因此目前無法區分負載造成的逾時與產品問題。

**下一步**
1. D-036：rel-swe-20262395 修正後，由 qa 在負載低於 12 時重跑。
2. SA-090：在負載低於 12 時重跑一次。
3. D-180 7e、7f：PM 裁決 Q3 後，qa 依裁決調整期望值重跑。
4. 以上全部通過後，rel-pm 再判定 REGRESS-37f7cf48f。

在這之前，回歸有新失敗，不得以 rc.2 完成 REGRESS 驗收，也不得進正式版（release gate 會擋）。

QA 實測：未通過（rel-pm 判定）
