**Task ID:** PR-1214-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-397 的 PR #1214（swe 分支 `D-397-swe-20262906`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d3ce59685010f43d092c9803bebf4f43a6c4d87b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-397 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-397-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/PR.diff | 362／28 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1214/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d3ce59685010f43d092c9803bebf4f43a6c4d87b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1214-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d3ce59685010f43d092c9803bebf4f43a6c4d87b
**Review：** PASS

任務 D-397（PR #1214，head d3ce59685010f43d092c9803bebf4f43a6c4d87b）：判定 PASS。

驗收條件：`cargo test -p oh-my-moda-cli --test it d397_` 6/6 PASS；無 D397-DEBUG / debug_log 殘留；6/6 測試綠燈。
- d397_attach_mode.rs 新增 6 支測試（startup_writes_effective_permission_mode、default_mode_written_and_absent_for_old_records、attach_record_overrides_cli_flag、respawn_preserves_permission_mode、unrecognised_record_mode_is_not_adopted、exited_session_attach_still_uses_recorded_mode），已註冊於 it/main.rs；以紀錄欄位為判定，避開 PTY 與模型時序。符合 REQ-036 AC-036-29／30（attach/respawn 沿用紀錄的 permission_mode，優先於 --permission-mode 與 settings.defaultMode；無法辨識值回退 manual，不採用更寬鬆模式），且 apply_mode_with_notice 仍走 apply_permission_mode，REQ-173 disable_bypass/disable_auto 閘門不變。
- interactive.rs 已不寫入 /tmp/d397_debug_interactive.log；diff 與全檔確認無 D397-DEBUG / debug_log 殘留，消除先前 review agent FAIL（head d10a267d70）的退回項目。
- scripts/module-baseline.json `interactive.rs::interactive_loop` 197→195，與 diff 行數相符（移除 4 列 D-018 註解，新增 2 列寫回呼叫），module_lint 基準一併更新並隨同 commit。
- 無巢狀重複目錄、備份／暫存檔、衝突標記、crates/ 外不會編譯的 .rs、新增憑證；未改動 scripts／hooks／.claude／.github／AGENTS.md 以外的流程檔（module-baseline.json 為基準同步，屬預期改動）。

先前三筆退回（CI lint run 53122236996；CI NEWFAIL run 53139849876；review agent FAIL head d10a267d70）對應的舊 head 已在本 head 修正（d3ce596850 移除 debug_log 殘留；attach 改為待背景工作者退出後再 edit_record、follow_log 加 10 秒上限；重複寫回已移除）。CI 執行不在本 tab 職權內重跑，以合併平台單所載 6/6 QUICK PASS 與 module_lint MODULE-LINT OK 為準。

備註：
- attach.rs：`let latest` 與 `let Some(conversation)` 出現兩次（第二次為 shadowing，行為相同），屬贅餘程式碼，建議後續淨化，非缺陷。
- d114_support/mod.rs 新增 `let abs = self.path(&file);` 未使用，可能觸發 dead_code 警告，不影響編譯與測試。
- apply_mode_with_notice 中「Absent 且有連結」的 else-if 分支邏輯上不可到達（相同條件已被第一個分支的 Some(Manual) 處理），死程式碼，不影響行為。
- docs/usage.md:4877 的 "private-key" 疑似憑證為既存內容，本 PR 僅於第 2561 列附近新增一行說明，未碰觸該處，不列為本次改動問題。
