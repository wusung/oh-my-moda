**Task ID:** PR-630-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-084 的 PR #630（swe 分支 `D-084-swe-20262237`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** db6f4c2047594335489cce4207c78d8858a9ccd9
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-630/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-084 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-084-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-630/PR.diff | 470／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-630/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-630/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `db6f4c2047594335489cce4207c78d8858a9ccd9`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-630-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** db6f4c2047594335489cce4207c78d8858a9ccd9
**Review：** PASS

摘要：以下依讀碼判斷，未執行測試（review 只讀），測試結果以 CI 為準。

符合 REQ-035 FR-035-04、AC-035-17 的 tools 部分與派工單範圍 1～4。`tool_filter::apply` 只從已登記的工具移除項目，結果是父層 settings 與類型清單的交集；空清單不限制，全部不認得時沒有工具，不會退回全部。`tool/agent.rs` 的 `invoke` 與 `agent.rs` 的 `build_exec_agent` 都在 `run` 之前套用。清單外的呼叫走 `loop_.rs` 既有的未知工具分支，不執行。主會話的工具表沒有被修改。

`build_exec_agent` 改為沿用父層 `subagent_manager`，是讓自訂類型在該路徑生效的必要修改。測試涵蓋自訂類型、內建 `explorer`、未設定與空清單、大小寫、父層排除與 deny、未知名稱、`forward-subagent`，並以標記檔確認 bash 是否執行。`docs/usage.md` 與 `docs/notes/swe/D-084.md` 都與任務相關，沒有發現無關改動。

不影響判定的觀察：類型清單為空時 `apply` 直接返回，裸名 deny 的工具仍會出現在子代理的工具清單，與修正前相同，也符合「未設定時與修正前相同」的要求。`--tools` 對主會話與子代理無效屬 SA-017，lead 已裁決不在本單。
