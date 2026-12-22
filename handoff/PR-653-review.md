**Task ID:** PR-653-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-210 的 PR #653（swe 分支 `SA-210-swe-20262246`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** daf3141f140dd93fd1433d70dd93f4955495260b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-653/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-210 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-210-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-653/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-653/PR.part-01.diff | 1179／155 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-653/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-653/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `daf3141f140dd93fd1433d70dd93f4955495260b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-653-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** daf3141f140dd93fd1433d70dd93f4955495260b
**Review：** PASS

摘要：已讀完兩份 diff，並對照 REQ-207（FR／AC-207-05、06、07、11）、REQ-249（FR／AC-249-04）、swe 交接單的 lead 裁決，以及 worktree 中的 loop_.rs、goal_loop.rs、bottom_bar.rs、interactive.rs、traits.rs、anthropic.rs。只讀審查，沒有執行測試；測試結果採 PR 說明所載。

進度列：符號輪替、動詞同回合不變、收到回應前無括號、token 寫法、thinking 10／20／30 秒切換與 2 秒後移除，都符合 FR-207-05。AnthropicModel 的 generate 本來就轉呼叫 generate_with_events，其他實作預設退回 generate，所以改走事件路徑不改變送出的內容、重試與回傳值。非互動模式（record 為 false）仍直接呼叫 generate。

完成列：正常完成才呼叫 complete，中斷與失敗都直接返回；/goal 自動接續共用同一起點，只印一列。showTurnDuration 預設 true，非終端不印。符合 FR-207-06。

建議清單：啟動輸出與 suggestions_block、generate_suggestions 一併移除，沒有殘留的呼叫端，符合 FR-249-04。改動範圍與任務一致，未改 scripts／hooks，沒有憑證、備份檔或巢狀目錄；crates/ 外的三個檔案是文件與本任務的驗收腳本。

不影響判定的說明：AC-207-05 的 35 秒 thinking、AC-207-06 的 10 秒與 65 秒回合沒有端到端實跑。35 秒與 65 秒依 lead 裁決由單元測試驗證；10 秒回合沒有專屬案例，格式與計時走同一段程式，部署後驗收可補跑。
