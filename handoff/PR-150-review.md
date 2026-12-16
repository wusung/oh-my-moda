**Task ID:** PR-150-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-208 的 PR #150（swe 分支 `SA-208-boot3-hooks-fmt`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** a3b4ca8662c795efb508deb1b37736a98225278b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-150/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-208 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-208-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-150/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-150/PR.part-01.diff | 953／344 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-150/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-150/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `a3b4ca8662c795efb508deb1b37736a98225278b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-150-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** a3b4ca8662c795efb508deb1b37736a98225278b
**Review：** FAIL
- SA-208｜實作缺陷｜① interactive.rs 刪除既有行為：bracketed paste（REQ-201，FR-201-02／AC-201-03/05）與 handle_model_command（/model 指令）被整段移除，pretype_gate、drain_available_stdin、stdin_has_buffered_data、collapse_echo_duplicate、process_stdin_line 皆消失，與 Jupyter 核心任務無關；baseline 以 interactive_loop 289→287 下修掩蓋此刪除。② jupyter.rs start_server 以 `["--NotebookApp.token=", &token]` 傳遞 token，實際子行程 argv 會把 uuid 當成獨立位置參數，Jupyter 不會採用該 token；session 記憶的 uuid 與伺服器實際隨機 token 不符，create_session／websocket 會認證失敗，AC-104-02／AC-104-03 無法在真實 Jupyter 伺服器通過。
其餘項目（--jupyter-kernel 條件註冊 JupyterTool、settings.jupyter_kernel 欄位與三站寫回、tool/mod.rs 註冊、jupyter.rs 經 /api/kernels/{id}/channels 發 execute_request 且 wire content 僅含 code、stream/execute_result/display_data/error 輸出擷取、shutdown 釋放子行程、mock 伺服器 6/6 單元測試、module-baseline.json 僅下修未調高、main.rs 247／app.rs::async_main 754／interactive_loop 287 符合基準）符合 REQ-104 AC-104-01..05 與 module-lint 驗收條件。請在原分支修正上述兩項後重推，重推前再執行 git merge main 與 module_lint.py --base main。
