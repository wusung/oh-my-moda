**Task ID:** PR-302-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-180 的 PR #302（swe 分支 `SA-180-swe-20261669`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7ff863b11c78919714f47b7a6f567feb212401e6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-302/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-180 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-302/PR.diff | 232／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-302/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-302/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7ff863b11c78919714f47b7a6f567feb212401e6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-302-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 7ff863b11c78919714f47b7a6f567feb212401e6
**Review：** PASS

SA-180（PR #302，REQ-128 權限閘門）：設定鍵採 REQ 規定的 `permissions.denyInsteadOfPrompting`（`settings.rs` `PermissionsSettings.deny_instead_of_prompting`，`#[serde(default, rename = "denyInsteadOfPrompting"]`）；`loop_.rs::permission_gate()` 的 `Decision::Prompt` 分支在 `deny_instead_of_prompting = true` 時直接回 `ToolPermission::Deny`，訊息含工具名稱 `{shown}` 與 `denyInsteadOfPrompting` 原因，不執行、不阻塞、回合繼續；未設定/false 時維持既有 `NeedsPrompt` 提示路徑（AC-128-01/03）。deny 規則由 `decide()` 先行回 `Deny`，本設定不改寫亦不放行（FR-128-05/06、AC-128-06）。非布林值在 `from_file` 分段解析時記入 `permissions：` 失敗並 `fail_closed=true`，載入階段報錯不靜默接受（AC-128-05；NFR-128-03）。行為僅分流於「將進入提示等待」的路徑（NFR-128-01/02），適用於頂層終端機、subagent、teammate（共用 `permission_gate`，FR-128-03；拒絕訊息留工具名稱與原因可稽核，FR-128-04）。
測試：新增 `loop_/permission_deny_instead_of_prompting_tests.rs` 2 測（Manual+true 寫檔直接拒絕；false 仍進提示；deny 規則優先序不變）與 `permission_gate.rs` 3 測（true 解析、缺失預設 false、非布林 fail-closed），AC-128-01/03/05、FR-128-05/06 皆有對應。
核對無誤：`mod mcp_permission;` 已保留（未導致既有 mcp 參數級 deny 測試失編）；diff 僅含本任務 5 檔（settings.rs、loop_.rs、permission_deny_instead_of_prompting_tests.rs、permission_gate.rs、docs/notes/swe/SA-180.md），無 scripts／hooks／.claude／.github／AGENTS.md 異動，無備份暫存檔、巢狀目錄、憑證；settings.rs 兩行 `///` 空白註解刪除屬同檔內 cosmetic 編輯，不影響行為。
