**Task ID:** PR-797-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-017 的 PR #797（swe 分支 `SA-017-swe-20262361`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** be6258960f406153083ef9d1a422297c78a7eefb
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-017 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/PR.part-01.diff | 698／408 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `be6258960f406153083ef9d1a422297c78a7eefb`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-797-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** be6258960f406153083ef9d1a422297c78a7eefb
**Review：** FAIL
- SA-017｜實作缺陷｜AC-016-09 未達：`--disallowed-tools "mcp__*"` 不涵蓋 ListMcpResourcesTool／ReadMcpResourceTool（permission_rules/mcp.rs 已還原），測試改以裸名 `mcp` 替代（ac016_09）；AC-016-04 未依 PM 裁決（REQ-016 OQ-1）實作小寫別名與 stderr deprecation，改為不分大小寫且無提示，測試同步改寫（ac016_04）。

審查結論：程式主路徑與 REQ-050 第 1 批相符：`selection::apply` 為唯一決定點，`Agent::new` 為唯一登記點，`tool_removals` 以 `retain` 移除，子代理複製同一份 settings 並繼承清單，`init` 由實際清單產生且 `Agent`→`Task` 只在顯示層對應。未見刪除既有測試、scripts／hooks 或 .claude／.github 改動，無憑證、衝突標記或備份檔。本次為只讀審查，未重跑 cargo；測試數字以交接單宣稱為準。

需求待釐清（不單獨構成判定，須 PM 裁決後才能收斂）：AC-016-11 以 `Stop` 取代 REQ 指定的 `SessionStart`，屬 AC 變更，須 PM 核准；AC-050-04 未驗收，SA 主張 ommd 無 skill 內嵌 `` !`cmd` `` 執行路徑，前提未獨立驗證；`ommd subagent` 子命令（commands/subagent/mod.rs:12）直接呼叫 `Agent::new`，未經 `apply_tool_selection`，`--tools`／`--restricted` 在該路徑無效，FR-016-10 未列此子命令，範圍須 PM 確認；docs/usage.md:39 寫「`--disallowed-tools "mcp__*"` 可關閉 MCP 工具」，與上列 AC-016-09 缺口矛盾，待 AC 定案後一併修正。
