**Task ID:** PR-634-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-138 的 PR #634（swe 分支 `D-138-swe-20262240`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d9cd7bcdbb932576b9dfec094ab680683fe62303
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-634/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-138 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-138-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-634/PR.diff | 647／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-634/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-634/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d9cd7bcdbb932576b9dfec094ab680683fe62303`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-634-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** d9cd7bcdbb932576b9dfec094ab680683fe62303
**Review：** PASS

摘要：讀完完整 diff，並對照 REQ-276（FR-276-10／11／12、AC-276-14）、REQ-296（FR-296-01、FR-296-05、NFR-296-02）與派工單 D-138-swe-20262240 的裁決及 8 條 AC，未發現阻擋合入的缺陷。本次只讀碼，未執行測試；測試通過數為 swe 回報。

核對結果：`print_code_review::handle` 在 `run_agent_turn` 之前直接 await 既有的 `code_review::command::run`，完成後結束行程，不會落入主模型請求。參數錯誤在 `task_started` 之前就 exit 1；審查失敗會補 `failed` 的 `task_notification`，原因寫到 stderr，exit 1。`--disable-slash-commands` 與非審查 prompt 直接返回，維持原路徑。判定表涵蓋 `slash_commands.rs` 全部分派分支與 `interactive.rs` 直接處理的指令，未知指令仍回 `Unknown command` 並帶原名稱。`default.rs` 縮成一行的 `match` 分支行為不變。crates/ 外的兩個檔（docs/usage.md、docs/notes/swe/D-138.md）都是派工單要求的。

不阻擋的觀察：`print_prompt_text` 會先去掉前導空白，因此 `-p "  /code-review"` 也會執行審查，與 FR-296-01 不同；派工單已裁決此現有行為留給 SA-318。`usage` 為 0（D-139）、`task_started.prompt` 放指令原文、不輸出 `<synthetic>` 訊息，lead 都已接受。
