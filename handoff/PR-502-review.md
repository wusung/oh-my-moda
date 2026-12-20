**Task ID:** PR-502-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-043 的 PR #502（swe 分支 `SA-043-swe-20261981`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 312136efc2bfd6b3a047f73bea6ad660602c22a2
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-502/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-043 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-043-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-502/PR.diff | 818／215 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-502/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-502/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `312136efc2bfd6b3a047f73bea6ad660602c22a2`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-502-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 312136efc2bfd6b3a047f73bea6ad660602c22a2
**Review：** PASS

SA-043 對照 REQ-043 FR-043-01～06、AC-043-01～08 逐條核對，結果相符。
- AC-01：`--permission-prompts` 只接受 host／none；非法值 exit 1，訊息列出 `host, none`。
- AC-02、AC-06：none 一律拒絕，訊息對標 CC P3，不詢問 prompt tool。
- AC-04：`-p` 預設 host，無 handler 時回「needs approval」，不讀終端（NFR-043-01）。
- AC-05：`--permission-prompt-tool mcp__<server>__<tool>` 經已註冊的 mcp 工具呼叫，傳 `{tool_name, input, tool_use_id}`。allow 套用 updatedInput；套用後的 merged_args 仍會經過 worktree 隔離檢查。deny 時 message 原樣作為 tool_result。server 不在 `--mcp-config` 時 exit 1。stdio 明確報錯（OQ-3 不在範圍）。
- AC-07：help 已移除 `~ CC dontAsk`／`~ CC bypassPermissions` 對照。
- AC-08：舊值 user／deny／auto 保留為別名，stderr 印 deprecation 並附替代寫法；host／none 不印。

程式面：
- 終端 y/n 詢問搬到 prompt_answer.rs，行為保留，含 FR-153-02 非 TTY fail-fast。
- PermissionPrompts 搬到 permission_prompts.rs，settings 以 re-export 維持相容。as_str 改為 host／none，rg 查無依賴舊字串的呼叫端。
- 既有測試（permissions_noninteractive、tool_result_is_error、單元測試）依新語意更新，沒有刪除受保護的行為。

範圍外檔案：
- scripts/module-baseline.json 只下修基準。
- docs/notes/swe/SA-043.md 是 swe 筆記。

無備份檔、巢狀目錄或憑證。

非阻擋觀察：
- run_streaming 在 mode=dontAsk 且 prompts=none 時回 none 的 P3 文字，不是 CC P7 的 dontAsk 文字。AC 沒有涵蓋這個情境。
- 非法值在 clap value_parser 內直接 `process::exit(1)`，這是刻意對齊 CC 的 exit 1。
