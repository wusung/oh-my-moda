**Task ID:** PR-735-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-224 的 PR #735（swe 分支 `D-224-swe-20262346`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 664975bf239ea3d88832b06b4afa2107a9033214
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-735/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-224 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-224-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-735/PR.diff | 591／81 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-735/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-735/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `664975bf239ea3d88832b06b4afa2107a9033214`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-735-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 664975bf239ea3d88832b06b4afa2107a9033214
**Review：** PASS

審查方式：讀完整份 diff，並讀 worktree 的 block.rs、inline.rs、wrap.rs、table.rs 與 REQ-315；只讀碼，未執行測試，也未自行與 Claude Code 並排。測試與並排結果取自 swe 的交接單。

符合需求：FR-315-06「與 CC 對齊的細節」五項與交接單範圍 2 的三個邊界情況都有實作與測試。AC-315-16 的整合測試涵蓋 100 欄、40 欄與 `/copy`。強調色目前沒有畫面使用（等 D-200），只以單元測試驗證 256 色的值為 174，因此 AC-315-16 的 `38;5;174` 尚未在畫面上驗證。

正確性：折行的減法不會下溢；窄寬度、超寬組合字元都能結束；`www.` 與實體的取代在連結內會還原；未見 panic 或切開組合字元的路徑。改動都在任務範圍內，沒有 scripts、hooks 或暫存檔；`Cargo.lock` 被 .gitignore 排除，新增相依不需提交它。

不擋合併的觀察（讀碼推得，未實測）：其一，`non_breaking_space()` 用 `parse()` 與 `from_str_radix()`，兩者接受正號，`&#+160;` 會被當成空白，依條文應原樣顯示。其二，`open_item()` 的 Tab 欄位只計入本層縮排，不含外層容器佔用的欄數；`> -` 後接 Tab 時，內容欄位與 CommonMark 不同，後續縮排較少的段落可能落到清單外，文字不會遺失。其三，表格儲存格仍用 `trim()`，格內開頭的全形空白會被去掉；交接單只要求段落。
