**Task ID:** PR-933-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-191 的 PR #933（swe 分支 `SA-191-swe-20262534`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 377aebb59545cb234074ce7a85e47a8105a663a6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-933/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-191 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-191-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-933/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-933/PR.part-01.diff | 1914／54 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-933/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-933/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `377aebb59545cb234074ce7a85e47a8105a663a6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-933-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 377aebb59545cb234074ce7a85e47a8105a663a6
**Review：** PASS

SA-191 第 1 段已實作 `run_in_background` 背景執行（立即回傳 task_id 與輸出檔）、背景任務註冊表（100 筆上限、只淘汰最舊已結束項目）、時限分級（互動會話無時限、-p 純文字 10 分鐘、其他無人值守 30 分鐘、timeout 上限 2 小時）、輸出檔 0600 與 `<session_dir>/tasks/<task-id>.out`（目錄 0700）、裸模式拒絕 `run_in_background`、子代理歸屬停止（SubagentRunGuard、Drop 時停止其啟動的任務，主對話不受影響）、離開 ommd 與訊號的 atexit 兜底（SIGTERM → 2s 寬限 → SIGKILL）、killpg(1) 防護（pgid ≤ 1 不送訊號）。T1、T2、T4、T5、T8 皆有對應測試並通過（sa191_background 6 passed、tasks:: 10 passed、time_limit 9 passed）；module_lint OK 1120，cargo check 兩 crate QUICK PASS。

未列入本段（第 2、3 段）：`/tasks` UI（REQ-191 非目標）、T6 deny/plan/PreToolUse 拒絕與沙箱寫外、T7 輸出超限實際測試。驗收條件 T1～T8 中已實作項目皆達成；未實作項目由合併單第 48 點與 REQ-191 非目標條文明確留待後續，不列為 FAIL。無可重現缺陷、無安全或資料遺失問題、無違反產品原則或 CI 必要規範、無合併衝突標記。

**備註：**
- default.rs `apply_print_background_tool` 註解說 stream-json 等用 30 分鐘（text_prompt=false），但程式碼傳 `true`（10 分鐘），註解與程式碼不一致（default.rs:771-791）。
- spawn_background 的 `stream_output_to_file` 會等 stdout/stderr 全部 EOF 才啟動 `monitor_child`；背景命令若持續輸出但不退出（如 `tail -f`），背景時限不會生效（spawn_background.rs:781-797）。屬第 1 段骨架限制。
- 互動會話傳入 `timeout` 會被靜默忽略（limit_ms = None），與「互動不設時限」一致，但模型不會收到提示（time_limit.rs:150-152）。
- BASH_DEFAULT_TIMEOUT_MS 只能調高，低於預設不生效，符合 FR-191-05（time_limit.rs:162-167）。
