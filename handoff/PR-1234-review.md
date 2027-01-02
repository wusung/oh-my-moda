**Task ID:** PR-1234-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-181 的 PR #1234（swe 分支 `SA-181-swe-20263046`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 93fd56ee49010186205c52082857294ef9478380
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-181 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/PR.diff | 1083／41 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `93fd56ee49010186205c52082857294ef9478380`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1234-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 93fd56ee49010186205c52082857294ef9478380
**Review：** PASS

摘要：PR #1234（SA-181-swe-20263046）共 17 檔案、+1083/−41，全部屬本任務：新增 apiKeyHelper 動態憑證模組（api_key_helper.rs + 單元測試與 tests/it 整合測試）、credentials.rs 分段解析（設定檔/憑證庫/環境變數 → apiKeyHelper → MODA_API_KEY → setup-token）、layer_merge 對 project/local 層 apiKeyHelper 在讀取前移除並印警告、managed 層優先覆蓋、model_origins 記錄來源層級、model_access 新增 AccessDenied::Other 並同步 doctor.rs 比對分支、docs/usage.md 補 apiKeyHelper 與 CLAUDE_CODE_API_KEY_HELPER_TTL_MS 條目。CI quick_test（oh-my-moda-config --lib，1384 測試通過，run 53256018046）與 module_lint 已顯示 PASS。未見可重現的正確性缺陷（無 panic/unwrap-on-user-input、無吞掉的錯誤）、未達成的驗收條件、刪除既有行為、與任務無關的改動、改到 scripts/hooks（僅 scripts/callsites.json 註記新增的 callsite）、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。REQ-181 對應項目（FR-181-01/02/03/05/06/07/09/10、NFR-181-01～05、AC-181-01/08/10 等；FR-181-04 401/403/JWT 重跑依 merge-platform 留給 PR 2，本 PR 未聲稱實作）在程式碼與文件中均有對應，head 與 PR 紀錄相符（93fd56ee49010186205c52082857294ef9478380，40 位）。

**備註：**
- credentials.rs segment C 的 setup-token（long_lived）未以 `provider == DEFAULT_PROVIDER` 做門檻，與段 A 的供應商隔離邏輯不一致（非預設供應商不應落回 setup-token，FR-323-12 精神）：非預設供應商若以 with_setup_token=true 呼叫 resolve_with 且 ~/.ommd/token.json 存在，會誤取 setup-token。目前唯一呼叫端 model_access::resolve_key 固定傳 DEFAULT_PROVIDER、key_source_with 傳 `|| None`、測試亦注入 `|| None`，故無可重現路徑；建議補門檻或註記。
- credentials.rs 模組 doc 頂部的優先順序說明仍為舊版（setup-token 第 4 項、MODA_API_KEY 混在環境變數段），與實作順序（model.api_key → ANTHROPIC_* → apiKeyHelper → MODA_API_KEY → setup-token）不符，建議同步更新。
- docs/usage.md:4883 被自動檢查標記為疑似憑證（private-key），為既存行，本 PR 未動至該行，不算本 PR 問題。
- scripts/callsites.json 新增一行縮進為 3 空格，與檔案慣例的 4 空格不同，純 JSON 格式問題，不影響功能。
- ApiKeyHelper 的 Debug 實作會印出 command 字串；目前的 debug log 行未印整體結構，但若未來以 `{:?}` 記錄 runner/Settings，可能將命令字串（可能含憑證材料）寫入除錯日誌，與 FR-181-09「不記錄憑證內容」有抵觸風險，建議審查日誌呼叫站。
- merge-platform 仍殘留「lead 審查不通過、暫緩合併」標記（參照 SA-181-swe-20263046.md，該檔未於 repo 現存），與本次 head 已含的 lead 審查回條內容可能不符，建議平台在合併前確認並清除，此不影響本次程式碼判定。
