**Task ID:** PR-494-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-050 的 PR #494（swe 分支 `D-050-swe-20261964`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 78cc6d18a5893ce9d7c2c0ec7aa1a1d036efefc0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-494/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-050 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-050-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-494/PR.diff | 259／71 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-494/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-494/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `78cc6d18a5893ce9d7c2c0ec7aa1a1d036efefc0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-494-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 78cc6d18a5893ce9d7c2c0ec7aa1a1d036efefc0
**Review：** PASS

D-050 對照合併單五條裁決全部符合。(1) 新增 `DEFAULT_SUBAGENT_TYPE = "general-purpose"` 並登記，`tool/agent.rs` 未指定時改用它；(2) schema enum 與 validate_args 都改由 `SubagentManager::agent_type_names()`／`get_agent_type()` 產生，刪除兩處寫死陣列，內建清單集中在 `subagent/builtin.rs`；Agent 端原本的重複登記已移除，`agent.rs:219` 與 `session.rs` 都經 `SubagentManager::new` 登記同一份清單，五個原有類型的 prompt／tools 與舊 Agent 版一致（default 改用較完整的 Agent 版 prompt，屬統一來源的預期結果）；(3) 未實作的 fork／claude／explore／statusline-setup 已從 enum 移除，crates 內 `"fork"` 等字串只剩 doc comment，`tool/agent.rs` 沒有 fork 特殊分支，不影響既有行為；(4) `create_subagent` 與 `forward` 的錯誤訊息都會列出可用類型；(5) 測試涵蓋 enum 逐值建立、預設 general-purpose、未知類型兩條路徑、自訂類型出現在 enum，且用 stub 模型並斷言 0 次對外連線。既有測試斷言的更新與本次行為變更一致。改動檔案都在 crates/ 內，沒有碰 scripts／hooks，沒有憑證、備份檔或與任務無關的改動。
