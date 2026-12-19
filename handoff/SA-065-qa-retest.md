# SA-065 qa 補測交接單

## 任務
- ID：SA-065（backlog line 320，目前狀態 Deployed，驗收證據不足）
- 來源：驗收 SA-065 證據不足（docs/acceptance/SA-065.md 行 18-19 `## 重驗` 段僅寫「請 qa 依 ACCEPT-procedure-qa.md 重驗」，無測試表格、無 ✅/❌、無真實輸出摘要；backlog line 320 仍為 Deployed，未標 Done/Redo）
- 交給：qa（qa tab 實測，依 skill reference/roles.md qa 節）
- 品質閘：qa 用已部署的 ommd 在 boot-sandbox.sh 沙盒逐條實測 4 條驗收條件，在 oh-my-moda/docs/acceptance/SA-065.md 末尾追加 `## 重驗` 段（含測試表格、✅/❌、真實輸出摘要），寫可重跑的 oh-my-moda/tests/acceptance/SA-065.sh，最後一行 `QA 實測：PASS（待 PM 判定）` 或 `QA 實測：FAIL（待 PM 判定）`；不判定、不改 backlog

## 背景
SA-065 驗收實測檔（oh-my-moda/docs/acceptance/SA-065.md，2026-12-16）4 條 AC-065-01～04 均因 `ommd doctor` 被當作互動模式 positional prompt 送往模型端點，model=moda 回 HTTP 400，未產生診斷報告，全部 ❌。Root cause：doctor 子命令未被 clap 暴露為頂級子命令（`ommd --help` 未列 doctor）。PM 判定 ACCEPTANCE FAIL（實作缺陷）。原重驗判定早於最後一次合入 main，屬過期判定（coordinator acc_stale 漏判），需重驗。

## 需補測的 4 條驗收條件（參考 oh-my-moda/docs/acceptance/SA-065.md）

| # | 驗收條件 | 驗證指令 |
|---|---|---|
| AC-065-01 | 執行 `ommd doctor` 時，系統應輸出版本、提交 hash、平台、安裝路徑等基本資訊，且無錯誤 | `ommd doctor` |
| AC-065-02 | 執行 `ommd doctor` 時，系統應檢查並輸出搜尋功能、自動更新、API 連線、遠端控制、組織政策、訂閱驗證狀態 | `ommd doctor` |
| AC-065-03 | 執行 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 ommd doctor` 時，報告應顯示「Auto-updates: disabled」且不測試 API 連線 | `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1 ommd doctor` |
| AC-065-04 | 報告輸出格式必須與範例一致（每行縮排、標點符號、布林值表示） | `ommd doctor` |

## Steps（依 skill reference/handoff.md §4.1 A.2：tool＋絕對路徑＋動作＋證據）

1. 確認 qa tab 狀態：`herdr tab list --workspace wD | grep qa`（若不存在，由推進器規則 6 開啟 qa tab，執行 `qa-start.sh ACCEPT-procedure-qa.md SA-065`）。
2. qa 用已部署的 ommd（`~/.cargo/bin/ommd`，來自 CI artifact）在 `boot-sandbox.sh` 沙盒逐條實測上表 4 條驗收條件。
3. 在 oh-my-moda/docs/acceptance/SA-065.md 末尾追加 `## 重驗` 段（不覆寫、不刪舊內容），標題必須以 `## 重驗` 開頭，包含測試表格（每條填「實測結果」✅/❌/⏭、「真實輸出摘要」取自本次執行輸出）與 `### 不符合與疑點`，最後一行 `QA 實測：PASS（待 PM 判定）`（全部 ✅ 才寫 PASS；任一 ❌ 寫 FAIL；有 ⏭ 時在上一節說明）。
4. 寫/確認可重跑的 oh-my-moda/tests/acceptance/SA-065.sh（若已存在則覆蓋）。
5. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda add oh-my-moda/docs/acceptance/SA-065.md oh-my-moda/tests/acceptance/SA-065.sh && git -C /home/ubuntu/Workspace/oh-my-moda commit -m "驗收實測 SA-065: PASS|FAIL（qa）" -- oh-my-moda/docs/acceptance/SA-065.md oh-my-moda/tests/acceptance/SA-065.sh`，貼 `git log -1 --stat` 真實輸出。
6. 完成後回報導出實測輸出摘要，供 PM 判定。

## 禁止
- qa 不判定、不改 backlog（狀態維持 Deployed，由 PM 判定後改 Done／Redo）。
- 不直接執行 gh；不 prompt 自己（此交接單僅派給 qa tab）。
- 不讀取、不印出、不傳遞 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*；程式碼、測試、log 不得含金鑰。
- 不 inline `-c user.name=...` / `-c user.email=...` on `git commit`。

## 預期產出
- oh-my-moda/docs/acceptance/SA-065.md（末尾追加 `## 重驗` 段：4 條實測結果＋最後一行 QA 實測：PASS|FAIL（待 PM 判定））
- oh-my-moda/tests/acceptance/SA-065.sh（可重跑）
- qa 回報實測輸出摘要
