**Task ID:** PR-722-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-213 的 PR #722（swe 分支 `D-213-swe-20262334`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 360537ec0a295e87d5eff71843cf6c3b7a589c43
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-213 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-213-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/PR.part-02.diff | 2888／13 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `360537ec0a295e87d5eff71843cf6c3b7a589c43`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-722-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 360537ec0a295e87d5eff71843cf6c3b7a589c43
**Review：** FAIL
- D-213｜實作缺陷｜`crates/oh-my-moda-cli/src/markdown/inline.rs:142` 的 `&self.ticks[&len]` 會因模型回覆的內容 panic。`backtick_runs()` 以整串反引號登記長度，不考慮跳脫；`escape()` 遇到反斜線加反引號時只用掉第一個反引號，`scan()` 接著從同一串的中間呼叫 `code()`，此時 `len` 是剩餘長度，`ticks` 沒有這個鍵就 panic。最小重現：一個反斜線後接兩個反引號（登記長度 2，查詢長度 1）；反斜線後接三個反引號（跳脫圍欄的常見寫法）登記 3、查詢 2，同樣 panic，除非同一段落另有該長度的反引號串。最後回覆與工具呼叫前的中間文字都走這條路徑，程式中沒有對應的 `catch_unwind`，該則回覆無法顯示。修正：改用 `self.ticks.get(&len)`，查無時原樣輸出剩餘的反引號；並在 `inline_elements` 補上反斜線後接 2 個、3 個反引號，以及其後另有相同長度反引號串的案例。

摘要：以靜態閱讀判定，未執行程式（本 tab 只有讀取工具）。三個 diff 檔已全部讀完。除上述缺陷外，FR-315-01、FR-315-06 與 AC-315-06～09 都有對應實作與測試；兩個出口共用同一轉換；`-p`、JSON 輸出、會話紀錄與 `/copy` 維持原文；沒有發現無關改動、憑證或備份檔。與 CC 的細節差異已由 PM 另立 D-224，不列為缺陷。

不擋合入的觀察：表格儲存格內的 Tab 沒有像段落一樣先換成空白（`table.rs` 的 `layout()` 直接呼叫 `inline::parse()`），寬度會算成 0，框線可能錯位；建議同一輪一併處理。
