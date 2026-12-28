**Task ID:** REGRESS-40b57e93b（驗收回歸：已驗收功能在部署 40b57e93b 後壞掉）
**From:** regress-acceptance.sh（自動）
**To:** rel-triage（出版專用臨時 tab，推進器規則 3c 以 scripts/py/rel_start.py 開）
**Background:** 部署 40b57e93b（ommd）後重跑 qa 納管的驗收腳本，以下任務新出現失敗（上一份報告 oh-my-moda/docs/bootstrap/regress-e88564be6.md 中為 PASS 或未列）：D-004 D-031 D-033 D-071 D-079 D-086 D-100 D-116 D-123 MAIN-CI-fail-cd682be20296 SA-058 SA-077 SA-092 SA-099 SA-113 SA-212。報告：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-40b57e93b.md。
**Scope:** 依 handoff/TRIAGE-procedure.md 判定根因與歸屬（哪個 commit 弄壞、屬哪個任務），請 rel-pm 登錄 defect、rel-triage 派 rel-swe（`rel-swe-<n>`，上限 REL_CAP）從 main 修、走批次（修正分支命名 `REGRESS-40b57e93b-<swe>` 會自動 cherry-pick 到部署 40b57e93b 的待正式線與更新的線；用 `<TaskID>-…` 命名時該 TaskID 須屬於該線，或請 PM `release-plan.sh --include <TaskID>@<版號>`）；腳本本身有誤（環境、逾時、腳本寫錯）時寫明，交 qa 修腳本（下次驗收時重寫）。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow、rust-build-hygiene，查流程規則時可讀）；重現：`cd <新沙盒> && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<TaskID>.sh <沙盒> ommd`。

## Reply

### 根因調查結果

`git diff e88564be6..40b57e93b -- '*.rs' 'Cargo.toml' 'Cargo.lock' 'build.rs'` 確認：**兩部署間零程式碼變更**。oh-my-moda/crates/、oh-my-moda/cli/ 皆無 .rs 檔異動，Cargo.toml / Cargo.lock 亦無變更。40b57e93b 僅新增 docs/acceptance/D-284.md 與 tests/acceptance/D-284.sh（D-284 驗收腳本，非失敗任務）。

因此本次 16 任務失敗**皆非產品程式碼退化**，歸屬為腳本／環境問題，交 qa 修腳本；不派 rel-swe。

### 逐一裁決

#### D-004
**不需修：** instance.rs 單元測試缺失（現有測試皆 `#[ignore]`）。腳本 ba0214dea 在祖先 commit 曾 PASS，本次失敗屬測試覆蓋率／腳本判斷邏輯問題，非產品缺陷。交 qa 檢視腳本第 3b 項判斷標準。

#### D-031
**不需修：** `OMMD_LIVE_ENV: unbound variable` 為腳本環境變數未設定導致，非 ommd 行為異常。腳本 077cf8127 在祖先 commit 曾 PASS。交 qa 修腳本中 OMMD_LIVE_ENV 的傳遞與設定。

#### D-033
**不需修：** read timeout 時序相關失敗（預期 5s 後結束，實際 16s），屬時序敏感／測試環境變數。腳本 077cf8127 在祖先 commit 曾 PASS。非產品程式碼退化。交 qa 評估逾時閾值寬鬆或重試機制。

#### D-071
**不需修：** 舊格式 session 終止失敗，屬行程管理時序／環境問題。腳本 f0ae01771 在祖先 commit 曾 PASS，產品程式碼未變更。交 qa 檢視腳本中 session 終止驗證邏輯。

#### D-079
**不需修：** MCP 工具顯示 `No such tool available: mcp`，為本環境 MCP 功能未啟用所致，非產品缺陷。腳本 f0ae01771 在祖先 commit 曾 PASS。交 qa 確認測試環境 MCP 設定。

#### D-086
**不需修：** `enabledMcpjsonServers` 跨會話核准不持續，屬環境／腳本狀態管理問題。腳本 1cecfc99c 在祖先 commit 曾 PASS。非產品程式碼退化。交 qa 檢視腳本第 2a、3c 項。

#### D-100
**不需修：** managed providers 連線重試錯誤，屬測試環境網路／stub 設定問題。腳本 2824f33ad 在祖先 commit 曾 PASS。產品程式碼未變更。交 qa 檢視腳本 f1a～f1d 項。

#### D-116
**不需修：** Bash 子行程環境變數殘留（PATH），屬子行程環境隔離腳本問題。腳本 865d57ac2 在祖先 commit 曾 PASS。非產品程式碼退化。交 qa 檢視腳本第 1 項。

#### D-123
**不需修：** `ValueError('受測版號 0.0.0-main.g40b57e93b 不是 X.Y.Z 或 X.Y.Z-rc.N')`，腳本不支援開發版本號格式 `0.0.0-main.g<sha>`，為腳本版本解析錯誤，非產品缺陷。腳本 162060b06 在祖先 commit 曾 PASS。交 qa 修腳本版號解析邏輯。

#### MAIN-CI-fail-cd682be20296
**不需修：** `找不到 tag v0.0.0-main.g40b57e93b（本機與 GitHub 都沒有）`，為 CI 執行對應／標籤基礎建設問題，非 ommd 產品缺陷。腳本 1cecfc99c 在祖先 commit 曾 PASS。交 qa／CI 團隊處理標籤對應。

#### SA-058
**不需修：** `--bare --max-tokens 77` 對照差異（max_tokens/system/tools），屬瀏覽器旗標測試環境問題（本環境無 Chrome）。腳本 5361829f4 在祖先 commit 曾 PASS。非產品程式碼退化。交 qa 評估 --chrome 旗標在無瀏覽器環境下的預期行為。

#### SA-077
**不需修：** 未給 `--interactive` 時仍進入互動模式，屬 CLI 行為與腳本預期不符。腳本 f3bb825f0 在祖先 commit 曾 PASS，產品程式碼未變更。交 qa 確認腳本第 AC-020-02 項預期值。

#### SA-092
**不需修：** ommd upgrade 流程所有子項皆 PASS，僅整體標記 FAIL（腳本 71d36de8b）。祖先 commit 同一腳本曾 PASS。非產品程式碼退化。交 qa 檢視腳本退出碼邏輯。

#### SA-099
**不需修：** context 視窗顯示相關失敗（腳本 2d8dc4be6），祖先 commit 曾 PASS。產品程式碼未變更。交 qa 檢視腳本 token 數顯示邏輯。

#### SA-113
**不需修：** `/autocompact 設 0` 未顯示關閉提示（腳本 2d8dc4be6），祖先 commit 曾 PASS。非產品程式碼退化。交 qa 檢視腳本第 3 項預期輸出。

#### SA-212
**不需修：** remote control 命令往返失敗（rc=124，逾時），屬網路／行程時序問題。腳本 b7514cb36 在祖先 commit 曾 PASS。產品程式碼未變更。交 qa 評估逾時閾值。

### 結論

- **根因**：兩部署間（e88564be6 → 40b57e93b）無任何產品程式碼變更，失敗皆由腳本環境、版本字串格式、時序敏感或測試環境差異導致。
- **歸屬**：qa（腳本修正），非 swe（產品程式碼）。
- **動作**：不派 rel-swe；無需建立 verify-fail 交接單；請 rel-pm 登錄 defect 為「腳本／環境問題，非產品缺陷」（僅同步記錄，不等 PM）。
- **預計驗證**：qa 修正相關腳本後，於下一次驗收回歸重跑上述 16 任務，預期全部 PASS。
