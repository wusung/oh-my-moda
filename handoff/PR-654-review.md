**Task ID:** PR-654-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-155 的 PR #654（swe 分支 `D-155-swe-20262261`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 3ab63247645540b5ec0a3ff09ecd74bd26dd4e41
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-654/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-155 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-155-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-654/PR.diff | 691／32 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-654/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-654/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `3ab63247645540b5ec0a3ff09ecd74bd26dd4e41`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-654-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 3ab63247645540b5ec0a3ff09ecd74bd26dd4e41
**Review：** PASS

摘要：已讀完整 diff，並核對 worktree 內的 `ask_line` 與四個改動的子命令。本審查只讀碼，沒有執行測試。

D-155：`ultrareview`、`purge`（單一專案、`--all`、逐項）、`import`（選來源、確認）、`auto-mode reset` 的詢問都改用 `stdin_gate::ask_line`，每題各呼叫一次。錯誤與 EOF 都走拒絕路徑，接受的答案與信任檔位置、格式不變；stdin 非終端時 `ask_line` 不移走既有輸入，多行管線仍依序回答。`purge.rs` 保留 D-165 的 `claude_json` 刪除與備份邏輯。測試涵蓋先輸入、詢問後輸入、連續詢問、管線、EOF、Ctrl+C，且執行前斷言 HOME 在暫存目錄下。

SA-088（lead 指示併入）：寫入前先建立設定目錄，摘要為「略過（已存在）」，符合 AC-068-04 與驗收退回的 #2b、#4b，兩項各有測試。

自動檢查列出的兩個 crates/ 外檔案是任務筆記，與任務相關。`purge --all -i` 不詢問就移除 `~/.claude.json` 專案項目，屬既有行為，swe 已回報 lead，不列為本 PR 缺陷。
