**Task ID:** PR-675-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-180 的 PR #675（swe 分支 `D-180-swe-20262288`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1a4474d5b390265bb9aa6933cd8d57df518bfebf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-675/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-180 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-180-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-675/PR.diff | 656／33 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-675/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-675/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `1a4474d5b390265bb9aa6933cd8d57df518bfebf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-675-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 1a4474d5b390265bb9aa6933cd8d57df518bfebf
**Review：** PASS

摘要：只讀審查，未編譯、未執行測試；測試結果以 swe 回報與 CI 為準。依 backlog D-180 四項要求核對：控制、雙向與隱形字元改為可見寫法；多行與依終端寬度折行的續行都縮排；轉換只用在輸出字串，執行、規則比對與紀錄仍用原文；字元述詞與 `tool_render.rs` 共用，原有 U+FFFD 替換的字元集合不變。

範圍：工具核准（含 subagent）、分類器退回詢問、ExitPlanMode、worktree 進入與移除、MCP 伺服器核准、ultrareview、purge 確認均已接上。以 `ask_line` 搜尋 src，沒有發現範圍內遺漏的核准提示；`/resume`、`/copy` 與資料夾信任已由 lead 裁決歸 D-181。`docs/notes/swe/D-180.md` 是任務單要求的檔案，沒有無關改動。

不擋合入的觀察：purge 清單的專案標籤若含換行，續行縮排 4 格，與項目列的縮排相同，可能看似多一列項目；真正的路徑仍完整顯示，也到不了行首。purge 的 dry-run 與結果摘要仍原樣輸出路徑，但不是等待決定的提示，不在本單範圍。
