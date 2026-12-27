**Task ID:** PR-878-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-365 的 PR #878（swe 分支 `SA-365-swe-20262497`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5d4bf372bd6a1f580d9caa5eb058815349f461ee
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-878/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-365 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-878/PR.diff | 307／15 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-878/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-878/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `5d4bf372bd6a1f580d9caa5eb058815349f461ee`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-878-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 5d4bf372bd6a1f580d9caa5eb058815349f461ee
**Review：** PASS

已完成 Steps 1～3 全部資料：PR-878-review.md 自身、checks.md、files.txt、SA-365-merge-platform.md、PR.diff（全讀）、REQ-323-multi-provider.md（FR-323-01／02／07／12；backlog SA-365 1a 驗收 AC-323-39～41）。

判定：PASS。三項 AC-323-39～41 均有實作與測試覆蓋，無可重現缺陷、無資料遺失、無手續文件問題：

供應商定義與名稱解析（FR-323-01／02／07）：`settings/provider.rs` `resolve_provider` 以第一個 `/` 切開 `provider/model`，前段與已定義供應商 id 完全相同時視為該供應商（後段斜線模型名保留，並帶入 base_url 作 endpoint），否則整字串回落 `moda` 當作其模型名稱；`is_valid_provider_id` 允許小寫英數、`-`、`_`、`.`、以英數開頭、最長 64 字元，`wafer.ai` 通過，`.acme`、`Acme`、`-acme`、空字串、65 字元拒絕（AC-41）。

金鑰隔離（FR-323-12；AC-323-41）：`credentials.rs` `config_key` 只對 `DEFAULT_PROVIDER`（moda）回退 `model.api_key`；`resolve_with` 非預設供應商僅讀 `providers.<id>.env`，不退回 `model.api_key`、`OMMD_*`、`ANTHROPIC_*`、`MODA_API_KEY`、`setup-token`；`OPENAI_API_KEY` 永遠不是 moda 金鑰來源。`openai/x` 在未定義 openai 時回落 moda，請求不含該金鑰。

檔案與相容：新增 `settings/provider.rs`、`settings/provider/tests.rs`；`settings.rs` 公開 `ProviderRef`、`resolve_provider`；`ProviderSettings` 新增 `base_url`/`name`/`env`；4 個既有測試僅補 `..Default::default()` 適應新欄位。未動 `handoff/`、scripts／hooks，無合併衝突標記、無備份暫存檔、無 crates/ 外 .rs。

CI build／test／lint 與 merge-guard 由腳本另判，以其結果為最終合併依據。

**備註：**
- `settings/provider/tests.rs` `provider_id_validation` 中 `wafer.ai` 與 `.acme` 的斷言各重複出現一次，屬測試小錯，不影響結果，建議下一輪清理。
- `provider.rs` 與 `credentials.rs` 各自保留 `DEFAULT_PROVIDER = "moda"` 常數（註解標註相同），未共用，屬設計取捨，非缺陷。
- FR-323-05 供應商網址格式檢查與 FR-323-06 無效供應商停用尚未於 1a 實作；交接單註明 1a 單獨合入時選用自訂供應商須回「尚未支援」、不送 moda，與本 PR 範圍一致，非本 PR 缺陷。
- merge platform 將 AC-323-40 條文寫為「未知供應商名稱報錯並說明」，但 REQ-323 FR-323-07 權威條文規定 1a 回落 `moda` 並當作其模型名稱；實作與測試依 FR-323-07 回落，與條文一致，非缺陷。
