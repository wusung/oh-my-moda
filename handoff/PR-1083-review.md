**Task ID:** PR-1083-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-098 的 PR #1083（swe 分支 `D-098-swe-20262756`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 120c05486916b5d4880e7caf00cce3966298b97a
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1083/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-098 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-098-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1083/PR.diff | 381／42 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1083/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1083/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `120c05486916b5d4880e7caf00cce3966298b97a`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1083-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 120c05486916b5d4880e7caf00cce3966298b97a
**Review：** PASS

任務 D-098（PR #1083，head 120c05486916b5d4880e7caf00cce3966298b97a）共 9 檔（381+／42-），全數閱畢，並與 REQ-261（D-098 對應 AC-261-03／04）及合併單驗收條件核對：`/tasks` 列出仍有效的 MCP 事件訂閱（`[訂閱中] <說明> — MCP 事件 <事件>（伺服器 <伺服器>）`，標題隨訂閱存在切換）、按 `x` 確認後以 `stop_by_user` 停止並把「the user stopped it」停止原因附於下一則請求、切換到 `bypassPermissions` 時以 `stop_active(BYPASSED)` 靜止全部訂閱且原因附於同一次請求、無訂閱時 `/tasks` 畫面不變、已核准訂閱於 `/tasks` 可見；新增 unit 測試與 CLI e2e（停止／取消／切 bypass／切 manual 對照）於該 head 已通過 CI。自動檢查亦確認無巢狀目錄、備份暫存檔、衝突標記、scripts／hooks／.claude／.github／AGENTS.md 改動、資源策略路徑或憑證。未發現可重現缺陷或未達成驗收條件，判 PASS。

**備註：**
- REQ-261 AC-261-04 列出的停止通知 method 為 `notifications/events/terminated`（或「連線不再收到事件」）；本 PR e2e 測試等待 `notifications/cancelled`，實作以 abort 訂閱背景工作的方式使連線不再收到事件，符合「或連線不再收到事件」條件，且該 head CI 已顯示 PASS，不列為 FAIL。
- `tasks.rs` 原有 `render`／`ordered` 由新增的 `items()`／`order_items()` 取代後仍保留 pub 定義、未移除，非缺陷，僅提及。
- 「拒絕規則改變」與「伺服器被停用」兩種停止條件仍未在會話中發生，與合併單「沒有做的部分」一致，非本 PR 缺陷。
