**Task ID:** PR-722-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-213 的 PR #722（swe 分支 `D-213-swe-20262334`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 14ab2fe471b13e9b9a2d00eeaf4b616a42d27ba0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-213 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-213-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/PR.part-02.diff | 3020／13 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-722/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `14ab2fe471b13e9b9a2d00eeaf4b616a42d27ba0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-722-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 14ab2fe471b13e9b9a2d00eeaf4b616a42d27ba0
**Review：** PASS

審查方式為靜態閱讀（三段 diff 全部讀完，並對照 REQ-315、交接單與 worktree 原始碼），沒有執行測試；測試結果以 CI 為準。

前一輪的 panic 已修正：`inline.rs` 的 `code()` 改用 `ticks.get(&len)`，查無時原樣輸出剩餘的反引號。`markdown/` 其餘的索引、切片與減法也檢查過，沒有找到模型文字可觸發的 panic。儲存格的 Tab 已先換成空白。`hostile.rs` 涵蓋跳脫反引號、符號組合列舉與隨機文字。

AC-315-06～09 都有對應的 PTY 或管線測試，斷言與條文相符。控制字元在解析前移除；最後回覆與工具呼叫前的中間文字共用同一轉換；stdin 不是終端的輸出、會話紀錄與 `/copy` 的路徑沒有改動。`d181_terminal_text.rs` 只因後續列縮排而更新期望值，移除控制字元的檢查仍在。`●` 的顏色屬 D-200，強調色 174 與巢狀編號等屬 D-224，未列為缺陷。`Cargo.lock` 在 `.gitignore` 內，diff 沒有該檔屬正常。

以下是不擋合併的邊界情況，由程式碼推得、未實測，可併入 D-224 處理。其一，`wrap.rs` 的 `advance()` 對 U+FE0F 一律加一格，本身已是兩格寬的 emoji 再接 U+FE0F（例如 ⭐️、⚡️）會算成三格，表格該列的右框線會偏一格。其二，`block.rs` 以 `trim()`／`trim_start()` 處理段落，會去掉行首的全形空白（U+3000），中文段首縮排不會顯示。其三，`open_item()` 計算符號後的 Tab 時從第 0 欄起算，`-` 後接 Tab 的項目內容縮排會多算一格，以 Tab 縮排的後續段落可能被當成項目外的程式碼區塊，文字不會遺失。
