**Task ID:** PR-797-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-017 的 PR #797（swe 分支 `SA-017-swe-20262361`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** ba6dd8b89990033828d8ad203f31d9d370922232
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-017 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/PR.part-01.diff | 766／410 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ba6dd8b89990033828d8ad203f31d9d370922232`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-797-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** ba6dd8b89990033828d8ad203f31d9d370922232
**Review：** FAIL
- SA-017｜實作缺陷｜刪掉既有行為：舊 `get_effective_tools_tools`（tools.rs 原第 533 行）以 `builtin_fully_denied(settings, …)` 移除設定檔 `permissions.deny` 的裸名內建工具；新程式的 `apply`（tools/selection.rs）與 `Agent::new` 不做此過濾。`remove_denied_tools`／`drop_denied_tools` 只在 `-p`（commands/default.rs:146）與互動（interactive.rs:135）呼叫，`agent-prompt`、`forward-subagent`、`session`、`plugin` 四個入口建立的 agent 仍會把被 deny 的內建工具（如 Bash）送往模型，違反 REQ-013 裸名 deny 自模型移除與 REQ-016 FR-016-06。四個入口的測試也未覆蓋。修正：四入口建立 agent 後呼叫 `remove_denied_tools`，並補對應測試後重推原分支 swe-20262361。

判定依據（僅讀碼，未執行測試）：checks.md 列出的兩個 crates/ 外檔案（docs/notes/swe/SA-017.md、oh-my-moda/docs/usage.md）與任務相關；無憑證、無備份檔、無 scripts／hooks／.claude 改動、無巢狀目錄。REQ-016 的 AC-016-01～10 與 REQ-050 的 AC-050-01～03、05、12 在讀碼層面與斷言相符。AC-016-11（SessionStart 實測）與 AC-050-04（skill 內嵌 shell）依 PM 釐清延後，不計為缺陷。非阻擋觀察：`--tools` 改為變長引數後，`--tools Read "提示詞"` 會把提示詞當成工具名吞掉，CC 同行為且符合 FR-016-01，不列為缺陷。
