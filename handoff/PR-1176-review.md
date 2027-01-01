**Task ID:** PR-1176-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-411 的 PR #1176（swe 分支 `D-411-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1e9489f343e44ea13d764b4e5efc8f69c465fd00
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-411 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-411-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/PR.diff | 489／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1e9489f343e44ea13d764b4e5efc8f69c465fd00`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1176-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 1e9489f343e44ea13d764b4e5efc8f69c465fd00
**Review：** PASS

判定摘要：D-411 將 `deniedModels` 的把關從「選模型時」前移到「三個模型用戶端送出請求前」，`oh-my-moda-model/src/model_gate.rs` 新增 `ModelGate`，`AnthropicModel`（anthropic.rs `generate_with_events`，`generate` 委派至此）、`ModaModel`（moda.rs `generate`）、`ChatCompletionsModel`（chat_completions/client.rs `generate_with_events`）皆在取金鑰、組請求內容之前呼叫 `check_builtin`/`check`，命中即回錯不送出，不重試、不切換備援；`with_model`/`with_fallback_next` 複製保留把關（`ModelGate` 為 `Clone`，內部 `Arc` 共用）。比對語義符合說明：內建端點把 `m1` 與 `moda/m1` 視為同一模型（六種變體皆比對）；自訂供應商僅比對 `<提供商>/<名稱>` 與裸名，不受 `moda/m1` 影響；只查 `deniedModels`，不查 `availableModels`（缺口歸 D-415）。建立端只在 `model_access.rs` 的 `anthropic`/`moda_with_model` 與 `model_access/custom.rs` 的 `build` 註冊把關，其他建構點（`route.rs`、`switch`、`child_model.rs`、`classifier.rs`）皆經 `model_for` → 上述三個建構子，無繞過路徑；三個 `stream` 實作皆回「未實作」錯誤，不存在不經 `generate` 的送出路徑。文件方面 `docs/usage.md` 補充 D-411 說明，新增 `docs/notes/swe/D-411.md` sweep 筆記。測試方面新增 `model_access/tests.rs::d411_copies_keep_the_gate` 與 `cli/tests/it/d411_model_gate.rs` 13 個入口測試，並已在 `tests/it/main.rs` 註冊；合併單所列 CI（model --lib 214 項、agent --lib 1736 項、cli d411_ 13 項）皆 PASS。本任務未引用 REQ 編號；`model_overrides.rs` 中的 REQ-177 為既有註解，未改動。

**備註：**
- PR.diff 含 TESTLIST commit 的大量 `// dNNN` / `// saNNN` 註解佔位行，純註解，不影響行為，不列為缺陷。
- 自動檢查標記 `docs/usage.md:4845` 的「private-key」為可疑憑證，但該行非本 PR 改動（本 PR 於 usage.md 僅 +1 行，約第 6569 列），屬既有內容，不阻塞合併。
- 本 PR 未引用 REQ 編號；若平台要求 REQ 對齊，應由 lead 補齊，不阻礙本 PR 合入。
