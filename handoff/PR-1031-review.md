**Task ID:** PR-1031-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-330 的 PR #1031（swe 分支 `D-330-swe-20262686`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 727516764bd970fb7d4cfc0d99516566418202f4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-330 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-330-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/PR.part-01.diff | 1488／68 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1031/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `727516764bd970fb7d4cfc0d99516566418202f4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1031-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 727516764bd970fb7d4cfc0d99516566418202f4
**Review：** FAIL
- D-330｜實作缺陷｜AC-41 規定 `--model acme/m1#high`（acme 已定義）須報錯且 acme 收到 0 個請求；但 `oh-my-moda/crates/oh-my-moda-config/src/settings/provider.rs:37-94` `resolve_provider` 不檢查 `#`，會解析為供應商 `acme`、模型 `m1#high` 並送出請求；同樣，`oh-my-moda/crates/oh-my-moda-config/src/settings/provider/parse.rs:1477-1480` `models.<key>` 含 `#` 僅警告略過該條目、供應商仍可用，未「時報錯」（FR-323-07、AC-41）。

**備註：**
- FR-323-40（1b 批）內容提前於 1a 實作：`oh-my-moda/crates/oh-my-moda-config/src/settings/provider/parse.rs:1287` 將 `headers` 列為認得鍵並驗證，REQ-323 規定 1a 單獨合入時 `headers` 應為不認得鍵（忽略並警告）；實作未洩漏標頭值（Debug 僅列名稱），不阻塞本批，建議與 PM／1b 對齊。
- CI 結果以合併單宣稱為準（oh-my-moda-config --lib 1211 過、0 失敗；oh-my-moda-cli d330_ 1 過、0 失敗），build／test／lint 仍由合併腳本另判；未以測試結果作為唯一 FAIL 依據。
- 其餘改動（供應商定義欄位與 id 驗證、逐筆停用、跨層依 id 合併、專案／local 層非 moda 忽略並警告、provider/model 名稱解析、moda 金鑰不洩漏）與 REQ-323 第 1a 批及 D-330 合併單說明相符；測試覆蓋較完整（parse/layers/definition/url_check/provider 及 d330 整合測試）。
