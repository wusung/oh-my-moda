**Task ID:** PR-690-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-182 的 PR #690（swe 分支 `D-182-swe-20262297`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 90ceeb688e4a4ab09f75807d3a184537c5802b01
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-690/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-182 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-182-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-690/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-690/PR.part-01.diff | 814／348 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-690/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-690/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `90ceeb688e4a4ab09f75807d3a184537c5802b01`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-690-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 90ceeb688e4a4ab09f75807d3a184537c5802b01
**Review：** PASS

摘要：兩份 diff 已全部讀完，並在 worktree 核對相關原始碼與派工單的做法 1～10、A1～A6。未執行測試（本 tab 只讀），測試結果以 CI 為準。

移除完整：`rg` 核對 `FsTool` 與 `"fs"`，crates/ 內已無工具登記；`KNOWN_TOOLS`、`TEXT_ONLY_TOOLS`、`advice.rs`、`tool_render.rs` 保留 `fs`，符合派工單第 4、6 點。模型硬呼叫 `fs` 時走既有的工具不存在分支。

換算正確：`--tools`、settings `tools`、自訂代理 `tools` 都經過 `replace_fs`，不分大小寫、去重、保留順序、同一行程警告一次。deny 過濾在換算之後執行；子代理只從已登記的工具移除，不會多出父層沒有的工具。

其他工具行為不變：`FileTarget::resolve` 移除預設 `.` 不影響 Read、Write、Edit、Grep、Glob，因為它們的 `file_use` 在參數缺漏或空字串時已先回 `None`。`bare_applies` 只去掉 `fs` 專用分支，deny `Read` 仍擋寫入。

自動檢查項目：`scripts/module-baseline.json` 只下修兩個基準值，兩份 `usage.md` 與 `docs/notes/swe/D-182.md` 為派工單要求。測試只移除 `fs` 案例，cwd 共用鎖屬派工單第 10 點。

非阻擋備註：`usage.md` 寫權限規則中的 `fs` 可以保留，但 `fs(路徑)` 啟動時仍會印改寫建議；這是派工單允許保留的既有行為。swe 回報的 `device_code_flow_end_to_end` 偶發失敗，其檔案不在本 PR 改動範圍。
