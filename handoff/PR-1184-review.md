**Task ID:** PR-1184-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-050 的 PR #1184（swe 分支 `SA-050-swe-20262795`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 310bc6a3df4c7783b60600c6203502ef9cf53b58
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1184/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-050 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-050-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1184/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1184/PR.part-01.diff | 925／68 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1184/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1184/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `310bc6a3df4c7783b60600c6203502ef9cf53b58`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1184-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 310bc6a3df4c7783b60600c6203502ef9cf53b58
**Review：** PASS

判定摘要：
SA-050 第 2 批（--restricted 受限模式）的實作已完整覆蓋 REQ-050 FR-050-01／06／07／08 與 AC-050-07／08／09。新增 `oh_my_moda_config::restricted` 模組作為單一開關，在 `cli/args/launch_paths.rs` 啟動時初始化，之後唯讀；各讀取端（設定來源、CLAUDE.md／AGENTS.md、skills、commands、代理、MCP、output style、自動記憶、code review、subagent、git fsmonitor 等）均依 `restricted::active()` 過濾使用者／專案／local 內容；寫入端透過 `restricted::check_write()` 拒絕設定檔與外掛登錄的變更；bypassPermissions 在受限時直接 exit 1；背景工作階段透過 `trust::keep_restricted` 將 `--restricted` 寫入 argv，重啟後仍受限。新增測試涵蓋發現來源、設定來源、寫入端、背景工作階段、accepted program、fsmonitor、沙箱保護等所有 AC。衝突解決後的 `mark_notified(&notified)` 單一參數簽名已在 `plugin_mcp.rs` 與 `session_plugins.rs` 同步更新，並由 `check_write()` 守護。`cargo build` 與 sa050_ 測試在 head 310bc6a3d 已通過。

備註：
- docs/usage.md:4887 被自動檢查標記為疑似私密金鑰，但本 PR 未動到該行（此 PR 只改 usage.md 約第 239-57 列），屬既存內容，不列為 FAIL。
- docs/notes/swe/SA-050.md 自註「尚未做：檔案工具範圍；AC-050-14 的 enabledPlugins 部分」，屬第 3 批開放工作，不阻擋本批合入。
- quick_test.py check oh-my-moda-cli 在 310bc6a3d 已 QUICK PASS；PR 原 CI 已過 oh-my-moda-config/agent/cli --lib 與 sa050_ 測試。
