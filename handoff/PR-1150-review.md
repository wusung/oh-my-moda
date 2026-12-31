**Task ID:** PR-1150-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-409 的 PR #1150（swe 分支 `D-409-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** eb91a319bbd10d2eda38843a234ddb24a96ccdfa
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-409 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-409-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/PR.diff | 143／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1150/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `eb91a319bbd10d2eda38843a234ddb24a96ccdfa`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1150-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** eb91a319bbd10d2eda38843a234ddb24a96ccdfa
**Review：** PASS

D-409 的驗收條件已達成：`deniedModels: ["m1"]` 搭配 `OMMD_MODEL=acme/m1` 判為 Blocked，對照 `["m2"]` 可啟動並送出 `m1`，兩者都有 CLI 整合測試覆蓋（`d409_denied_models.rs`，含 0 請求斷言）。`Settings::resolve_default` 的供應商判斷與 `model_allowed` 一致，原本三處 `model_policy.resolve_default` 呼叫（`settings.rs`、`model_settings.rs` 兩處）都已改用它。本次為讀碼審查，未執行測試，也未查閱 CI 結果。

**備註：**
- 行為改變（讀碼推論，未實測）：`enforceAvailableModels: true`、`availableModels: ["opus"]`、`OMMD_DEFAULT_OPUS_MODEL=acme/m1`、預設模型解析為 `acme/m1` 時，舊版判 Unchanged，新版因家族條目不算自訂供應商（`model_policy.rs` 的 `is_allowed_custom`）而改道，目標可能是字面值 `opus`（改道候選只過濾封鎖）。新判斷與 `docs/usage.md` 的 FR-323 說明一致，不涉及被封鎖模型外送；建議併入 D-415 確認改道目標的處理。
- `moda/<模型>` 等其他繞過路徑不在本 PR 範圍，由 D-411 處理。
- checks.md 的 `docs/usage.md:4833`（private-key）不在本 PR diff 內；本 PR 對該檔只改「管控與計價」一行。

