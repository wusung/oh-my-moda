**Task ID:** PR-1060-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-365 的 PR #1060（swe 分支 `SA-365-swe-20262710`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** eb3d1c722183fc242a5224790639f26056253f36
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1060/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-365 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1060/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1060/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1060/PR.part-02.diff | 2235／275 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1060/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1060/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `eb3d1c722183fc242a5224790639f26056253f36`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1060-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** eb3d1c722183fc242a5224790639f26056253f36
**Review：** PASS

SA-365（PR #1060，head eb3d1c722183fc242a5224790639f26056253f36）：已讀完 checks.md、files.txt、SA-365 合併單與 PR.part-00/01/02 三份 diff，並對照 REQ-323（oh-my-moda/docs/requirements/sa/REQ-323-multi-provider.md）。未發現可重現缺陷；未達成的驗收條件無；無資安或資料遺失問題；無違反產品原則；合併單所列 CI（sa365_ 14、d330_ 27、sa035_ 55、fork_session 6、d124_ 16、agent --lib 1416、model --lib 158／整合 123）皆顯示通過，不以「測試會失敗」作為 FAIL 理由。

改動與驗收條件對應：模型檢查與清單（catalog::models/check、`--list-models`、`/model` 列出、AC-19、FR-323-10/11/40）；會話中換自訂供應商、失敗維持原模型、送出前印去向 notice（model_command、generate.rs destination_notice、FR-323-16）；fallbackModel 跨供應商（FR-323-16）；恢復會話時供應商已移除則報錯並提示 `--model`，新增 agent_provider 欄位且舊紀錄可照常讀取（FR-323-28、AC-24）；可攜式工具呼叫 id，換回 moda 時整理 id、會話檔保留原值（FR-323-23、AC-22）；availableModels／deniedModels 對自訂供應商以完整 `provider/model` 判定（is_allowed_custom、AC-21）；計價只採用 modelPricing 完整名稱費率，無設定時顯示未計價並加 --max-budget-usd 警告（effective_price、warn_unpriced、AC-20）；headers 啟動驗證與 doctor Custom Providers 區塊不列值與金鑰、不連線（FR-323-40／41，AC-42/43/44）；docs/usage.md 與 docs/notes/swe/SA-365.md 更新。

無 FAIL 理由：沒有對使用者輸入的 panic／unwrap、沒有吞掉錯誤的新路徑、沒有刪除既達行為（未定義自訂供應商時行為不變，NFR-323-03 由 has_custom_provider 門檻保護）；未改 scripts／hooks／.claude／.github／AGENTS.md；無備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證；checks.md 自動檢查項目皆無誤（無衝突標記、無重複巢狀目錄）。

備註：
- model_policy.rs 模組註解與 settings/fallback.rs 文件註解仍引用已刪除的 `filter_fallback_chain`，屬文件過時，不影響編譯與行為。
- 自訂供應商無金鑰時，`--list-models` 仍列出該供應商的靜態 models；全部供應商失敗才以結束碼 1 結束，符合合併單說明，屬設計取捨。
- doctor/providers.rs 中 `provider_key` 失敗時顯示 `key: none` 而非錯誤原因，屬輕微不足，不影響判定。
- SA-365 合入後維持 In Progress（effort 實作移至 SA-179、Responses API 為第 2 批），係合併單所載規劃，非本 PR 缺陷。
