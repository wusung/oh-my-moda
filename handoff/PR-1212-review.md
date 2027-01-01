**Task ID:** PR-1212-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-401 的 PR #1212（swe 分支 `SA-401-swe-20262909`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 66d1b17019edb5da7223a67cdee084d9e7bc715b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1212/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-401 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-401-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1212/PR.diff | 380／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1212/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1212/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `66d1b17019edb5da7223a67cdee084d9e7bc715b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1212-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 66d1b17019edb5da7223a67cdee084d9e7bc715b
**Review：** PASS

判定摘要：
SA-401（PR #1212，head 66d1b17019）四項驗收條件均已在測試中覆蓋，且實作符合 REQ-338 與 AC 條文：
- AC-338-01（FR-338-01）：全部 17 鍵型別正確 → `Settings::load_with_report` 載入成功，無「did not load」警告，不 fail-closed（crates/oh-my-moda-cli/tests/it/sa401_display_settings.rs::ac338_01_all_keys_type_correct_loads、::ac338_01_each_key_parses_to_expected_type）。
- AC-338-02（FR-338-01）：`autoScrollEnabled: "nope"` 型別錯誤時該鍵退回預設 None，`permissions.deny` 對照規則仍生效，`permissions_fail_closed` 為 false、`fail_closed_source` 為 None，整個設定檔未 fail-closed（::ac338_02_type_error_settings_still_effective、::ac338_02_type_correct_counterpart）。
- AC-338-05（FR-338-05）：全部未實作鍵設為非預設值載入成功，與未設定情形等價（::ac338_05_unimplemented_keys_non_default）。
- AC-338-06（FR-338-06）：`NOT_APPLICABLE` 共 17 鍵且齊全，載入全部鍵不報錯（::ac338_06_config_excludes_unimplemented_keys）。

實作核對：
- settings.rs：新增 17 個 `Option<T>` 頂層欄位（auto_scroll_enabled … input_needed_notif_enabled）與 Default 值 None，pub mod display_interaction。
- settings/from_file.rs：鍵級 `serde_json::from_value(...).ok().unwrap_or_default()`，型別錯誤不 fail-closed、不使整個檔失效（REQ-011）。
- settings/display_interaction.rs：NOT_APPLICABLE 共 17 鍵，依字母序，附不可適用理由（FR-338-05、FR-338-06）。
- tests/it/main.rs：`mod sa401_display_settings;` 依字母序登記（sa395_tools_support 與 sa403_managed_text 之間）。
- docs/usage.md：新增不適用清單，標「v0.12.0 起，尚未出版」。
- docs/notes/swe/SA-401.md：新增 SWE 筆記。

合規性：無刪除既有行為、無與任務無關改動、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、無衝突標記、無實際憑證。module_lint 指標皆符合：settings.rs 368 行→約 423 行（<800），新測試檔 228 行（<800），單一函式皆 <100 行，無檔內測試區塊，測試檔已登記於 main.rs。

**備註：**
- sa401_display_settings.rs 會異動 HOME、OMMD_SETTINGS_FILE 等環境變數，AGENTS.md 規範此類測試首行需寫 `isolated!()`（cli tests/it 已匯入 isolated 模組），現文件未寫，僅以 ENV_LOCK 序列化本檔內測試。建議在各 #[test] 開頭補 `isolated!()`，避免與同一整合測試執行檔內其他模組並行時互相干擾。不列為 FAIL：這屬推測性干擾風險而非可重現的輸入→錯誤缺陷，且 CI 建置／測試由腳本另行判定。
- docs/usage.md:4891 的「private-key」命中為既有 TLS 憑證規則說明文（非實際金鑰），且不在本 PR 改動區塊（約 538–562），屬既有內容，無需處理，不算本單問題。
