**Task ID:** PR-440-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-196 的 PR #440（swe 分支 `SA-196-swe-20261899`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 06d9765ff32ae6863e74751c5947a42db853f084
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-440/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-196 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-196-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-440/PR.diff | 500／148 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-440/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-440/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `06d9765ff32ae6863e74751c5947a42db853f084`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-440-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 06d9765ff32ae6863e74751c5947a42db853f084
**Review：** PASS

SA-196 Redo 逐條對應 PM 退回範圍（docs/acceptance/SA-196.md 第 38～44 行）：(1) 超限訊息 `max_turns_error` 含上限值、來源、`--max-turns`、`OMMD_MAX_ITERATIONS`／`OMD_MAX_ITERATIONS` 與優先序，文字 stderr 與 json `result` 同字串（AC-196-02／11、FR-196-06）；(2) `--help` 揭露優先序、兩個環境變數名與模式預設（AC-196-08），sa184 測試僅排除 `OMD_MAX_ITERATIONS`，理由有 PM 範圍 2 支撐；(3) no-progress 改為 `NoProgressAbort` 型別錯誤，`stop_after_tool_error` 先替目前與 `pending_tool_call_ids` 剩餘的 tool_use 補 tool_result 再送一次 wrap-up，run／run_streaming 兩條路徑皆接上，其他錯誤原樣回傳（行為不變）；(4) `limit_reached`：m≥2 時第 m 回合為 wrap-up、m=1 時一般回合後本地摘要，符合 Lead OQ-2(b)，`--max-turns 3` 共 3 次請求有 CLI 整合測試；(5) `-p` 改由 `configure_print_mode` 傳遞，預設無上限，互動維持 1000，env 解析經 `lookup_env` 保留舊名後備與棄用警告；(6) usage.md 補齊 (a)～(d)。已核對 `push_tool_result`／`tool_definitions`／`emit_assistant_event`／`pending_tool_call_ids` 均為既有方法與欄位，呼叫端 `tool_call_id` 在 register 前已自 pending 移除，不會重複補 tool_result。未見 unwrap 於使用者輸入、刪除既有行為、憑證或無關改動；scripts/module-baseline.json 僅下修行數（拆檔後縮減），屬本任務。

供 qa／PM 參考（不構成 FAIL）：AC-196-03 條文寫「模型收尾訊息」，但上限 1 時依 OQ-2(b) 無法再送 wrap-up 請求，實作改以本地摘要（含已完成／未完成／建議下一步）收尾，PR 已揭露此取捨，請 qa 依此判定 AC-03。swe 改動 tests/acceptance/SA-196.sh 的 #4／#4b／#5／#7 預期工具次數（N→N-1）與 PM 疑點 B 裁決一致，請 qa 複核；該腳本第 917 行 skip 7 的原始碼佐證 `rg -n 'DEFAULT_MAX_ITERATIONS: u32' crates/oh-my-moda-agent/src/loop_.rs` 已失效（常數改名為 `DEFAULT_MAX_ITERATIONS_INTERACTIVE` 並移至 loop_/max_turns.rs），建議後續順手更新。
