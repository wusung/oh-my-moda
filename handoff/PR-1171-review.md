**Task ID:** PR-1171-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-187-seg2 的 PR #1171（swe 分支 `SA-187-seg2-swe-20262775`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e077363c6a46917db7eaaa9a9a9193100ef11c2f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1171/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-187-seg2 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-187-seg2-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1171/PR.diff | 234／23 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1171/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1171/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e077363c6a46917db7eaaa9a9a9193100ef11c2f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1171-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head:** e077363c6a46917db7eaaa9a9a9193100ef11c2f
**Review:** PASS

判定：PR #1171（SA-187-seg2-swe-20262775）只實作「提問作答後以摘要取代工具標頭與原始結果」，11 個檔案（234 加／23 刪），皆屬 SA-187 第 2 段範圍；無與任務無關的改動，未動到 scripts／hooks／.claude／.github／AGENTS.md，無 crates/ 外的 .rs、無備份暫存檔、無巢狀重複目錄、無衝突標記。

與 SA-187-seg2 派工單（SA-187-seg2-lead.md）實測要點及 PR 說明逐條核對，皆符合：
- 作答後印 `● Answered Claude's questions:`，每題一列 `· <題目> → <答案>`；未作答題目不列；全部未作答送出時不印（tool/ask_user_question.rs、tool/ask_user_question/summary.rs、tool_render/question.rs；cli/tests/it/sa187_seg2_summary.rs 已驗證）。
- Esc / Ctrl+C / 審閱頁取消印 `● Declined to answer Claude's questions:` 並列各題與選項；回合直接中斷，不回到 tool_call.rs 印結果。
- 題目換行併為空格，控制字元經 visible_inline 轉為可見後輸出；非 UTF-8 環境退化為 `-`；非 TTY 不動作。
- 送回模型的純文字（answer.rs::text）不變；`--resume` 重放不變；參數錯誤或 hook deny 的提問仍以一般工具標頭／結果顯示（tool_call.rs、tool_render.rs::render_outcome）。
- tool_call.rs 僅對 `AskUserQuestion` 略過標頭與結果，其他工具行為不變。

CI：head e077363c6 於 oh-my-moda-agent --lib 1734 項通過、oh-my-moda-cli sa187_ 13 項通過（run 53020313619）、d023_ 10 項通過；新增 tool_render::question 單元測試與 sa187_seg2_ 端對端測試。與 REQ-187 無衝突（結果格式仍為純文字、中斷語意不變、-p／子代理不提供工具）。

備註：
- docs/usage.md:4841 為自動檢查命中（private-key 規則），屬預存內容；本 PR 僅在約第 645 列新增說明，未改動該區域，不列為本 PR 缺陷，可單獨處理。
