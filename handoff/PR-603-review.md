**Task ID:** PR-603-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-117 的 PR #603（swe 分支 `D-117-swe-20262209`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e61d69c88e92044c949f1ba998e486baba6ffa3a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-603/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-117 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-117-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-603/PR.diff | 902／38 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-603/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-603/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e61d69c88e92044c949f1ba998e486baba6ffa3a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-603-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e61d69c88e92044c949f1ba998e486baba6ffa3a
**Review：** FAIL

- D-117｜實作缺陷｜守衛可用陣列寫法繞過，違反 FR-293-13／AC-293-12。專案檔 `ommd.json` 寫 `{"permissions":["bypassPermissions"]}`（或 `["default","auto"]`，第二個元素是 prompts）時，`project_mode_guard.rs` 的 `strip()` 在 `obj.get_mut("permissions")?.as_object_mut()?` 直接回傳 `None`，不移除也不警告。之後 `Settings::from_obj` 仍會解析成功：`PermissionsSettings`（settings.rs:338）用 derive 的 `Deserialize`，各欄位都有預設值或 skip，serde_derive 1.0.230 會產生 `visit_seq`，serde_json 1.0.157 的 `deserialize_struct` 接受 `Value::Array`，依欄位順序填入 mode、prompts，沒有 failure、不觸發 fail-closed。`deep_merge` 遇到型別不同時由高層整個取代，所以使用者層的 permissions 物件（含 deny）也會被蓋掉。結果是 repo 內容仍可讓 `-p` 免核准執行 Bash，正是本任務要堵的情況。建議：專案層的 `permissions` 不是物件時視為解析失敗（移除該鍵、印警告並 fail-closed），或讓所有層的 `permissions` 只接受物件；並補單元測試與端對端測試，涵蓋 mode、prompts 兩個位置，以及使用者層已有 permissions 物件的情況。

以上由閱讀原始碼與相依套件原始碼得出，本審查只讀，未實際執行。

其餘核對結果：物件寫法的行為符合 FR-293-13、FR-289-03、AC-289-04，包含 defaultMode／mode 並存、大小寫、YAML、改用較低優先層的值、`--settings` 指向 repo 內檔案、家目錄啟動，警告只進 stderr。diff 內的 D-100 改動（overlay_managed、read_managed、managed_tests、d100_managed_model、D-100 筆記）屬已合入 main 的 PR #597，不算無關改動。`scripts/module-baseline.json` 只下修基準，沒有放寬。未發現憑證、備份檔或巢狀重複目錄。
