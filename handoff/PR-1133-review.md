**Task ID:** PR-1133-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-230 的 PR #1133（swe 分支 `D-230-swe-20262800`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 9d9f719e56f054317a2268138cf5f91d5f824a18
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-230 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-230-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/PR.diff | 942／80 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1133/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `9d9f719e56f054317a2268138cf5f91d5f824a18`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1133-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 9d9f719e56f054317a2268138cf5f91d5f824a18
**Review：** PASS

判定摘要：D-230 / PR #1133（head 9d9f719e56）已將 `/permissions add|remove` 與「不再詢問」的寫入目標從 `writable_settings_path()` 的 `ommd.json` 優先順序改為專案本機層 `.claude/settings.local.json`（新增 `permission_rules/destination.rs` 的 `permission_destination()` / `permission_add_remove()`），沙箱佔位檔經 `sandbox_placeholder::settings_exists()` 跳過，並補上符號連結拒寫（檔案與 `.claude/` 目錄）、新建檔 0600、`.claude/` 新建 0700／既有目錄不變、after_create 僅於本機層呼叫且失敗轉為忽略警告、環境變數 `$OMMD_SETTINGS_FILE` opt-out 等機制，且同步修回導致先前退回的兩項（經 `reject_links` helper 拆分後 `add_rule_to_file` 103→89 行、lint 回復 OK；`destination.rs` 已匯入 `dirs`，lib 與 CLI 整合測試可編譯）。驗收條件 AC-322-01～07（依 2026-12-31 PM 裁決：AC-322-04 改全域忽略、AC-322-05 改非 git 時寫 cwd 本機層）與 FR-322-01～06 各有對應測試；`-p` 模式下 `/permissions` 維持 `Unavailable`（registry.rs:62，本 PR 未動，與 REQ-013／REQ-296 無衝突）。依任務回報：module_lint MODULE-LINT OK 1695（baseline 未調高），config/lib d230 7 passed、permission_rules 169 passed、sandbox_placeholder 7 passed，cli d230_sandbox_placeholder 12 passed，均 QUICK PASS；未以「測試可能失敗」列為 FAIL 理由。

備註：
- docs/usage.md:4896 的 private-key 憑證旗標：本 diff 未觸及該行，現行檔亦無此字串，屬既存／過期旗標，非本次改動問題，無需處理。
- docs/usage.md 新段落置於既存警告區塊之中，並帶兩行空白，屬排版問題，建議 lead 斟酌移位，不影響判定。
- `add_rule_to_file` 的 `is_local_layer` 依呼叫時的 `std::env::current_dir()` 判定；跨執行緒變更目前目錄的呼叫端需自行同步，建議補註說明。
- 0600／0700 僅於 `#[cfg(unix)]` 套用，Windows 維持系統預設權限，為既有跨平台捨棄，非本 PR 回歸。
