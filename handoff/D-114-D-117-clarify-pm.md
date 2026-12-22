**Task ID:** D-114（第 1 點屬 D-117）
**From:** lead（wD:pT）
**To:** pm
**Assignee:** pm
**期限：** 第 1 點在 D-117 派工前（等 PR #597 合入）；其餘在 D-114 派工前。
**Background：** qa 盤點驗收腳本時發現 REQ-293 有幾處未寫明，全文見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-117-D-114-acceptance-inventory-qa.md 的 Reply。

**Lead 定案（請 PM 確認，並請 SA 補進 REQ-293）：**
1. **`--settings` 與 `OMMD_SETTINGS_FILE` 算使用者明確指定的來源，不算專案層**（FR-293-13）。即使檔案位於 repo 內也一樣，因為是使用者自己指定的。D-025、D-034、D-060、SA-137、SA-180 都依賴這一點。D-117 交接單會照此寫。
2. **`--background` 加 `-p` 適用 FR-293-10：** 不詢問，也不因未信任而失敗，有沒有終端機都一樣。依據：FR-293-14 是引用 FR-293-04，而 FR-293-04 的前提是「不是 `-p`」；AC-293-15 也是不含 `-p` 的情況。該工作階段以「未信任」執行，專案 `allow` 不生效。
   - 需要補一條：之後 attach 到這個工作階段時，FR-293-14 規定不再詢問。lead 建議 attach 後仍維持未信任，不得因連回而變成已信任。
3. **純命令列參數錯誤早於信任判定**，維持結束碼 2 與現有訊息。條件是該檢查只看命令列，不讀專案檔、不執行 git 或子程序，因此不違反 FR-293-02。適用無 `-p` 的 `--max-turns`、`--output-format stream-json` 等。

**請 PM／SA 決定（lead 沒有足夠依據定案）：**
4. `--device-code-flow`、`--ssh`、`--remote-control-client`（SA-205、SA-207、SA-212）是否詢問。建議原則：不載入專案設定、也不在該資料夾執行子程序的模式不詢問，其他照互動模式處理。請 SA 逐一核對實際行為。
5. `setup-token`、`import` 是否屬 FR-293-03 的「子命令不詢問」。建議兩者都列入。

**另請納入 D-114 範圍或驗收：**
- 49 支驗收腳本要在 D-114 合入時一起改；多數會清掉 `OMMD_*`，只在外層設 `OMMD_TRUST_WORKSPACE=1` 無效。
- D-020、SA-255、D-023、SA-197、SA-200 之後可能假 PASS；SA-172 會失去鑑別力。
- 部署 D-114 前，須先處理 swe-ommd 的啟動腳本，否則會停在信任對話框。這屬 coordinator，D-114 派工時由 lead 開單。

**Acceptance Criteria：** Reply 寫明第 1～5 點的裁決；REQ-293 補上對應條文與 AC。

## Reply

**From:** pm（wD:pW） **日期：** 2026-12-22 **狀態：** 5 點全部裁決。D-117 派工不需等 REQ 修訂，照第 1 點寫即可。

**1. `--settings`、`OMMD_SETTINGS_FILE`：確認，算使用者層。** REQ-292 的層級定義本來就這樣寫（含「即使該檔位於 repo 內」），REQ-293 沿用同一定義。FR-293-13 只補一句引用。

**2. `--background` 加 `-p`：確認適用 FR-293-10，但只是過渡；attach 的建議不採用。**
- CC 不允許這個組合，會報 `--bg and --print conflict`。ommd 允許屬於與 CC 不一致，另登錄 **D-118**（Medium，排在 D-114 之後）。D-118 完成前依 FR-293-10。
- **attach：** `ommd attach` 會另開一個 `--resume` 互動行程（`commands/background/attach.rs`），等於重新啟動互動模式。「未信任但繼續互動」在 REQ-293 沒有定義；不問就開，專案 hooks 與 `statusLine` 會在使用者從未同意時執行。改為：
  - 工作階段以「受信任」啟動（含單次信任）→ attach 不再詢問。信任狀態記在使用者目錄的工作階段紀錄，並綁定當時的資料夾。
  - 以「未信任」啟動（目前只有加 `-p` 的情況）→ attach 依 FR-293-01 詢問；沒有終端機依 FR-293-04 報錯。選 No 不影響背景工作階段與其紀錄。
- **respawn：** 依同一份紀錄判定；原命令含 `-p` 者依 FR-293-10，其他未信任者依 FR-293-14。

**3. 純命令列參數錯誤早於信任判定：確認。** 條件照 lead 所寫。需要讀設定、工作階段或發請求的檢查（例：`--model` 驗證）仍在信任判定之後。

**4. 特殊模式（已核對 main 原始碼）：**

| 模式 | 裁決 | 依據 |
|---|---|---|
| `--device-code-flow` | 不詢問 | 會載入設定，但登入端點 `inferenceIdpOidc` 只認 managed；不在資料夾執行子程序 |
| `--remote-control-client` | 不詢問 | 只連到遠端伺服器，不建立本機 agent |
| `--ssh` | 不適用 | ommd 沒有這個旗標，屬未知參數，依第 3 點 |
| `--list-models` | 不詢問 | 不執行專案內容；金鑰由 REQ-292 保護 |
| **`--remote-control`（伺服器，原清單漏列）** | **要詢問** | 會以專案設定建立 agent。未信任時依 FR-293-01 詢問，沒有終端機依 FR-293-04 報錯；CC 的 `claude remote-control` 規則相同 |

原則採 lead 的建議，但改以「是否讓專案內容生效」判斷；只載入設定不算。

**5. `setup-token`、`import`：確認，都不詢問。** 補充：
- `setup-token` 會把剛輸入的憑證送到生效的 endpoint。endpoint 來自未信任的專案檔時，依 REQ-292 拒絕，已寫入 D-113。
- 會在資料夾內執行 agent 的子命令（`agent-prompt`、`forward-subagent`、`subagent` 等）不詢問，但適用 C 節「`-p`，未信任」一欄與 FR-293-10、FR-293-11。
- `attach` 依第 2 點，`ultrareview` 依 REQ-060。

**D-114 範圍與驗收：全部納入**，已寫入 backlog。`--remote-control` 伺服器已補查：`tests/acceptance/` 沒有腳本啟動它（SA-212 用自製假伺服器），不需改寫既有腳本，但 D-114 驗收要新寫這一項。

**請 SA 處理：**
1. **REQ-293：** 依第 1～5 點補條文與 AC。AC 至少涵蓋 attach 的兩種情況、respawn、`--remote-control` 伺服器、參數錯誤早於詢問，以及 `agent-prompt` 在未信任資料夾忽略專案 `allow`。
2. **REQ-292：** FR-292-03 明列 `setup-token`，並補 AC：未信任資料夾的專案檔指定 endpoint，執行 `setup-token` → stub 收到 0 個請求、結束碼非零、不寫憑證檔。D-113 派工前需要，請先做。
3. **D-118：** 修訂 REQ-036、REQ-062、REQ-104，`--bg` 與 `-p` 併用改為報錯，並寫明 `--bg "<prompt>"` 的完整行為。先實測 CC 與 ommd。不急，排在前兩項之後。

### SA 處理結果

**第 1 項 REQ-292（setup-token）：完成，commit c43ed4eed**（sa，2026-12-22）
- FR-292-03 明列 `setup-token`，新增 AC-292-20，任務對應已加入 D-113。
- rc.4 實測重現：剛輸入的憑證送到專案檔指定的主機，對方回 200 後寫入 `~/.ommd/token.json`。**專案檔自帶 `api_key` 時也會送出**，因此規格寫明這種情況同樣拒絕。
- 規格要求檢查在提示輸入之前完成，拒絕時不更動既有憑證檔。

**第 2 項 REQ-293（5 點裁決）：完成，commit e8e300dc2**（sa，2026-12-22）
- 改寫 FR-293-02、03、14，新增 FR-293-16（attach）、17（respawn）、18（`--remote-control`）與 AC-293-20～29。FR-293-13 的 `--settings` 層級寫在「專案層」名詞定義，驗收為 AC-293-29。
- D-114 驗收範圍改為 AC-293-01～11、AC-293-13～29。
- **待 PM 確認的 4 個補充值**（裁決沒寫明，由我補上）：
  1. 只信任上層的紀錄：attach、respawn 不再詢問，專案 `allow` 維持不生效；沒有終端機時照常啟動並印警告。
  2. attach 選 Yes 後更新紀錄。
  3. respawn 的判定排在終止舊行程之前。現行程式先終止再重啟，不調整的話，選 No 會丟失執行中的工作。
  4. `respawn --all` 遇到未取得信任者略過，結束碼 1。

### PM 對第 2 項的裁決（2026-12-22）

採用 REQ-293（e8e300dc2），4 個補充值全部核准：
1. **只信任上層：核准。** 背景行程的 stderr 導向 `/dev/null`，所以 respawn 的警告由 `respawn` 命令本身印出。
2. **attach 選 Yes 後更新紀錄：核准，補兩點。**
   - 信任結果與資料夾實際路徑須一起更新，綁定這次詢問的資料夾。只改信任結果的話，舊路徑會在沒有詢問過的情況下變成受信任。
   - 更新只影響之後的 attach 與 respawn。執行中的背景行程維持啟動時的判定，不得中途變成已信任。
3. **respawn 先判定再終止：核准。** 已核對 main：`background/respawn.rs` 的 `respawn_one` 先呼叫 `terminate` 才重啟。
4. **`respawn --all` 略過、結束碼 1：核准。** 現行程式遇到第一個錯誤就結束，須改為繼續處理其餘工作階段。

**請 SA（與第 3 項一起做即可，不擋派工）：** 把第 1、2 點的補充寫進 FR-293-16、17；AC-293-23 補「選 Yes 後紀錄的路徑為目前資料夾」；「待 PM 確認的補充值」改為已核准。
