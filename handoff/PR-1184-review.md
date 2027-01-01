**Task ID:** PR-1184-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-050 的 PR #1184（swe 分支 `SA-050-swe-20262795`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b920ae46209be15b92a8d0f9f52d86a438ffe523
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1184/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-050 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-050-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1184/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1184/PR.part-01.diff | 939／67 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1184/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1184/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b920ae46209be15b92a8d0f9f52d86a438ffe523`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1184-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b920ae46209be15b92a8d0f9f52d86a438ffe523
**Review：** PASS

判定摘要：SA-050 PR #1184 修正 `plugin_mcp.rs::notify` 改呼叫 `hook_notice::mark_mcp_notified`，將外掛 MCP 告知正確寫入 `mcp_notified` 欄位（此前誤寫入 `hooks_notified`，導致 `sa384_plugin_mcp_policy::installed_plugins_are_announced_once_before_their_servers_start` 斷言失敗）。同時實作 `--restricted` 第 2 批：設定來源不讀使用者／專案／local（僅 `--settings` 與 managed）、自動探索不載入使用者與專案內容、拒絕 bypassPermissions 與設定寫入、背景工作階段沿用限制、暫停逐字稿清理。各讀取點與寫入端均已加 `restricted::active()` / `check_write()` 守衛，測試涵蓋 AC-050-07～09、13、14。CI `quick_test.py check` 與 sa384 測試皆 QUICK PASS（run 53142236393）。未見編譯錯誤、憑證、衝突標記、巢狀重複目錄或與任務無關的改動。

備註：
- docs/usage.md:4887 列有「private-key」疑似憑證，但係預先存在內容，非本 PR 新增，不列為 FAIL。
- `--restricted` 暫不限制檔案工具範圍（第 3 批，屬已知開放線），文件已註明「部分實作」，不屬本 PR 缺陷。
- session_agent.rs 在受限時不套用儲存代理的 session_prompt 與 final_model，符合 SA-050「不載入專案代理定義」原則。
