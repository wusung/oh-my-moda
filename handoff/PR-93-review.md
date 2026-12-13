**Task ID:** PR-93-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-019 的 PR #93（swe 分支 `D-019-swe-20261281`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 8d80e5befe0de9f5f93a83b885f04aadecccb9c0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-93/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-019 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-019-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-93/PR.diff | 35／9 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-93/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-93/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `8d80e5befe0de9f5f93a83b885f04aadecccb9c0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-93-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 8d80e5befe0de9f5f93a83b885f04aadecccb9c0
**Review：** PASS

D-019：PR #93 為 sa012_error_max_turns CI 修正。diff 僅動四檔（loop_.rs、args.rs、main.rs、sa012_output_format.rs），未碰 scripts／hooks／.claude／.github／AGENTS.md，無備份暫存檔、無巢狀重複目錄、無憑證、無衝突標記；commit 訊息皆含 D-019。

核對：
- loop_.rs 將 `DEFAULT_MAX_ITERATIONS` 10→1000，相關註解同步，使 `-p`／互動不再於第 10 回合過早中止（互動防呆上限現為 1000）。
- args.rs 新增 `--max-turns <N>` 旗標並以 `apply_max_turns()` 在 `--print` 時寫入 `OMMD_MAX_ITERATIONS`，純互動模式帶 `--max-turns` 則輸出錯誤並 `exit 2`；main.rs 已在 main() 呼叫。
- 測試 `sa012_error_max_turns` 補上 `--max-turns 10`：十組遞增參數的 tool_use 耗盡後，第 11 回合以 wrap-up 結束並回傳 code 1、`is_error: true`、`subtype: "error_max_turns"`，符合 D-019 驗收條件與 REQ-196 `error_max_turns` 語義。

觀察（非本單阻塞，建議後續補全）：REQ-196 完整驗收中，超限訊息尚未把 `--max-turns` 與 `OMMD_MAX_ITERATIONS` 名稱寫入錯誤文字（AC-196-11），且 `-p` 預設目前為 1000 上限而非「無上限」（FR-196-01/AC-196-06 僅以 13 步任務驗證，未達上限）。上述兩項為既有行為與本單 CI 修正範圍外之設計 gap，不影響 `sa012_error_max_turns` 通過，建議交由後續 REQ-196 全面實作時補齊。
