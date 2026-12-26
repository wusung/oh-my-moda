**Task ID:** PR-843-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-383 的 PR #843（swe 分支 `SA-383-swe-20262454`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ecbd347dbcc671453a666be750a7becb75a4c3ff
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-383 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-383-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/PR.diff | 399／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-843/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `ecbd347dbcc671453a666be750a7becb75a4c3ff`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-843-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ecbd347dbcc671453a666be750a7becb75a4c3ff
**Review：** PASS

SA-383 的 FR-333-01、02 與 AC-333-01、02 主要情境已實作。前輪退回的 manifest `outputStyles`（含無技能情境）已修正，並有單元與整合測試。本輪為靜態審查，未執行測試。

**備註：**
- `.mcpb`／`.dxt` 缺警告（可重現）：manifest 寫 `"mcpServers":"./db.mcpb"` 時，`plugin/unsupported.rs:108-115` 的 `read_inside` 無法解析為 JSON，計數 0。有技能時安裝不警告；無其他元件時回報 `no plugins found`。REQ-333 在 FR-333-03（第 1 批 SA-384）條文內寫「依 FR-333-01 警告」，批次歸屬不明確，故不列 FAIL。請納入 SA-384 驗收，或另立任務；SA-384 移除 MCP 警告時須保留此項。
- manifest `commands`／`agents` 以目錄字串或陣列內目錄宣告時，每個項目計 1（`plugin/unsupported.rs:59-63`）。例：`"commands":"./cmds/"` 內有 3 個 `.md`，警告顯示 `commands 1`。警告仍會出現，REQ 未定義 manifest 路徑項目的計數單位。
- 既存問題：URL 安裝的暫存檔在 `install_from_url` 返回時即刪除（`commands/plugin/install.rs:231-257`），其後 `load_plugin_dir`（第 124 行）讀不到檔案，因此 `plugin install <URL>` 不會出現元件警告。建議另立任務。
- AC-333-02 的 `--plugin-dir` 路徑沒有整合測試；依程式碼，`discover_loadable` 已套用 `present()`。
