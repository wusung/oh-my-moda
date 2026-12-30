**Task ID:** PR-1031-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-330 的 PR #1031（swe 分支 `D-330-swe-20262686`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0c064e3149047f93d246414936dfa55ab69fee75
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-330 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/PR.part-01.diff | 1589／80 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0c064e3149047f93d246414936dfa55ab69fee75`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1031-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 0c064e3149047f93d246414936dfa55ab69fee75
**Review：** PASS

D-330（PR #1031，head 0c064e314）：19 個檔案，限於 docs/notes/swe/D-330.md 與 oh-my-moda/crates/oh-my-moda-config/（含 CLI 整合測試 d330_providers.rs 與 tests/it/main.rs 模組註冊），未觸碰 scripts／hooks／.claude／.github／AGENTS.md，無巢狀重複目錄、備份／暫存檔、衝突標記或憑證，全部 .rs 位於 crates/ 內，與任務範圍（REQ-323 第 1a 批：供應商定義、設定層合併、provider/model 名稱解析）相符。

逐條核對 REQ-323 驗收條件：FR-323-02 id 格式與保留 id（provider/definition.rs）；逐一解析，一筆無效只停用該筆，moda 永不進 disabled（provider/parse.rs）；baseURL 必填、https、http 僅限本機、無帳號／查詢／片段／變數（provider/url_check.rs）；跨層依 id 整筆取代、專案／local 層非 `moda` 者忽略並警告（settings/layer_merge.rs、provider/layers.rs）；providers_disabled 與 provider_defined／disabled_reason（settings.rs、settings/from_file.rs）；模型名稱含 `#`：resolve_provider 回 Err、models 含 `#` 鍵使該供應商停用並列出原因（FR-323-07、AC-41）；Debug 不印金鑰與標頭值（NFR-323-01）。先前 lead 審查要求的修正（providers_disabled 回填、None 不發 notice、overlay_managed 不再整段替換 providers、keep_default 移除空 providers、url_check 改用 Url::host() 判斷本機、無自訂供應商時 moda/x 不切開）皆已納入此 head。

CI（head 0c064e314）：oh-my-moda-config --lib 1214 過、0 失敗、2 略過（run 52691491211）；oh-my-moda-cli d330_ 1 過、0 失敗（run 52691942469），與合併單記載一致，不以測試失敗列為 FAIL。

備註：
- AC-41 端對端部分（`--model acme/m1#high` 選用時 acme 收到 0 個請求）由後續批次接上，本 PR 僅以單元測試驗證 resolve_provider 與 parse_models；PR 說明已註明此一分工。
