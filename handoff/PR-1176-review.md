**Task ID:** PR-1176-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-411 的 PR #1176（swe 分支 `D-411-swe-20262792`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b06b417b0b7ed7e2dfdada171ca38da2e742c4f2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-411 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-411-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/PR.diff | 379／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1176/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b06b417b0b7ed7e2dfdada171ca38da2e742c4f2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1176-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b06b417b0b7ed7e2dfdada171ca38da2e742c4f2
**Review：** PASS

D-411 送出模型請求前一律檢查 deniedModels：三個用戶端（Anthropic Messages、moda /chat/completions、自訂供應商 Chat Completions）在組請求、解析金鑰之前皆呼叫 ModelGate；被封鎖即回錯誤，不進入重試，不改送其他模型。比對涵蓋用戶端名稱與實際送出 ID，內建端點另補 `moda/` 兩向寫法（m1＝moda/m1），自訂供應商只比對 `<供應商>/<名稱>` 與供應商後的 ID（封鎖 `moda/m1` 不波及 `acme/m1`）；僅查 `model_policy.denied`，不碰 `availableModels`（缺口歸 D-415）。三個建立入口（`anthropic`/`anthropic_or_setup_token` 共用 `anthropic_with`、`moda_with_model`、`custom::build`）皆注入同一 gate，`with_fallback_next` 複製會保留 gate（agent crate 單元測試 `d411_copies_keep_the_gate` 已涵蓋）。setup-token 用戶端僅呼叫 `GET /v1/models`，不送模型請求，與設計說明一致。`docs/usage.md` 已補充管控說明；`docs/notes/swe/D-411.md` 記錄設計與本輪衝突修正。CLI 整合測試 `d411_model_gate.rs` 13 項（`d411_*`）各以「封鎖目標 vs 改封 m2」跑兩次，CI run 53126038391 QUICK PASS 13 項；與驗收條件四點一一對應。

備註：
- docs/usage.md:4876 的 `private-key` 命中自動檢查的憑證規則，但該行非本 PR 改動（本 PR 僅在 docs/usage.md 第 6604 行插入一行），屬既存內容，不由本 PR 負責，判定不影響。
- 無 REQ 編號與本 PR 關聯，故未另行核對 REQ 驗收條文；以 D-411-merge-platform.md 的四點驗收條件為準。
