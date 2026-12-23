**Task ID:** PR-630-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-084 的 PR #630（swe 分支 `D-084-swe-20262237`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a2a979c0a7c17f2dc123d10f66367004abd913f6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-630/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-084 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-084-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-630/PR.diff | 485／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-630/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-630/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a2a979c0a7c17f2dc123d10f66367004abd913f6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-630-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** a2a979c0a7c17f2dc123d10f66367004abd913f6
**Review：** PASS

摘要：D-084 的 diff 已全部讀完，並讀 worktree 原始碼核對（只讀，未執行測試）。兩條會送模型請求的子代理路徑（`tool/agent.rs` 的 `invoke`、`agent.rs` 的 `build_exec_agent`）都在設定類型與 `inherit_skills` 之後套用 `tool_filter::apply`；之後的 `tools_for_run` 只會移除工具，子代理的 `mcp` 為 `None`，不會把清單外的工具加回來。篩選只移除、不重新登記，結果是父層設定與類型清單的交集；空清單保留全部，全部不認得時沒有工具並警告一次，符合派工單範圍 1～4 與 AC-035-17 的 tools 部分。測試涵蓋自訂類型、`explorer`、未設定／空清單、大小寫名稱、父層排除、裸名 deny、`forward-subagent` 與主會話清單不變。未發現無關改動、刪除既有行為、憑證或暫存檔；`docs/` 兩檔與任務相關。

不影響判定的觀察：類型清單列出 `mcp__…` 名稱時，因子代理目前沒有 MCP 工具，會印「unknown tool」警告，字面容易誤解為名稱打錯。PR 說明所列 `d052_mcp_session_load` 5 項失敗未在此查證，由 CI 判定。
