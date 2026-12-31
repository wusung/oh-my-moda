**Task ID:** PR-937-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-348 的 PR #937（swe 分支 `SA-348-swe-20262564`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 2e926f6537bdb9f723630c1f37490e689e233787
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-937/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-348 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-348-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-937/PR.diff | 799／21 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-937/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-937/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2e926f6537bdb9f723630c1f37490e689e233787`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-937-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2e926f6537bdb9f723630c1f37490e689e233787
**Review：** PASS

SA-348 第 1 段（PR #937，REQ-311 批次 3：`plugin validate` 檢查外掛 hook）：15 個檔、799 增／21 刪，diff 全讀完。對照 REQ-311（FR-311-24、FR-311-26、AC-311-03、AC-311-20）與分批建議批次 3（僅驗證、不執行 hook，不改外掛載入與安裝）：

- `oh-my-moda-agent/src/plugin/hooks/check.rs`（新 `check_dir`、`check_manifest`、`has_hook_file`）與 CLI `oh-my-moda-cli/src/commands/plugin/validate/{hooks.rs,validate.rs}` 接駁：JSON 語法錯誤附行與欄；最外層須為物件且須有 `hooks` 鍵；事件名稱不明則報錯（大小差異附正確名稱）；事件值須為陣列、項目須為物件並含 `hooks` 陣列；hook 須為物件；`type` 須為字串且已知；command 須有非空白命令；http 須有合法 url；`onFailure` 須是 continue/block；`args` 須為字串陣列（null 為錯）；manifest 路徑須以 `./` 開頭、存在、為一般檔案，且解析符號連結後仍在外掛目錄內；`hooks/hooks.json` 本身為外部符號連結時仍照內容檢查。未加引號的 `${CLAUDE_PLUGIN_ROOT}` 僅警告、`timeout` 不合法僅警告並改用預設值。訊息只列檔案、事件名稱、項目與原因，不回顯 command/url/args/headers（單元與端對端測試皆有假金鑰斷言）。
- 驗收：壞 JSON 結束碼非零（`code(1)`）；未加引號變數警告且結束碼 0（AC-311-20）；只有 hook、沒有技能的外掛通過 `plugin validate`，有 `hooks/hooks.json` 時不另報「找不到外掛」（AC-311-03）。
- `hook_on_failure::hook_errors` 對外公開並與 `drop_invalid` 共用，行為與訊息不變；`hook_events`/`hook_types` 新增 `is_known`/`is_supported`（`similar`/`display_name` 亦公開），僅改可見度，既有邏輯未動。
- 測試：單元 `plugin/hooks/check/tests.rs`（238 行）與端對端 `tests/it/sa348_validate_hooks.rs`（175 行，已登記 `tests/it/main.rs`）；CI（head 2e926f653）：`oh-my-moda-cli sa348_` QUICK PASS 11、`oh-my-moda-agent --lib hooks::check` QUICK PASS 22。先前 review FAIL 退回的兩項斷言（`wrapper_inside_inline_table_is_unknown_event`、`sa348_event_and_wrapper_rules`）於同一 head CI 已 PASS，依 `handoff/SA-348-verify-fail.md` lead 裁決不成立、不改 `check.rs`。刪除 `sa348_plugin_dir_still_warns_d201`（CI 60 秒），同等覆蓋由 `d201_hook_events.rs::plugin_hooks_warn_once_and_do_not_run`（0.126 秒）提供，測試旁兩處輸入已補註解說明完整清單內容。
- 文件：`docs/usage.md` 增 hook validate 項目並標明僅檢查不執行；`docs/notes/swe/SA-348.md` 開發筆記。

未發現可重現的正確性缺陷、未達成的驗收條件、安全或資料遺失問題、與任務無關的改動；無備份／暫存檔、巢狀重複目錄、衝突標記、憑證；未碰 scripts／hooks（系統層）、.claude、.github、AGENTS.md（crates/ 下的 plugin/hooks 與 plugin/validate 為任務本身程式碼）。

**備註：**
- `check_dir` 的根目錄若 `canonicalize` 失敗會靜默略過 manifest 內 hooks 路徑檢查；呼叫端皆傳入現有目錄，非缺陷，僅備查。
- 本 PR 僅第 1 段；SA-348 批次 1（執行 hook）與批次 4（腳本遺失例外）仍未完成，任務本身不得因此標記完成（PR 說明已註明，非本 PR 缺陷，不列為 FAIL）。
