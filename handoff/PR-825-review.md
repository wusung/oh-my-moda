**Task ID:** PR-825-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-199 的 PR #825（swe 分支 `D-199-swe-20262434`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 207806c7708c0d492210c00a34a662a0f5c087bf
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-825/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-199 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-199-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-825/PR.diff | 426／64 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-825/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-825/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `207806c7708c0d492210c00a34a662a0f5c087bf`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-825-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 207806c7708c0d492210c00a34a662a0f5c087bf
**Review：** FAIL
- D-199｜實作缺陷｜回合中送達會越過排在前面的 `/clear`。重現：固定底部區、工具執行中依序排入 `/clear`、`after`。`take_mid_turn`（oh-my-moda/crates/oh-my-moda-cli/src/input_queue.rs:179-188，第 182 行只依 `kind == Message && !alone` 分割，不看前面的命令）在該批工具結束後取走 `after`，送進清除前的舊對話；`/clear` 到回合結束才執行。結果：模型在舊脈絡處理 `after`，新會話收不到它。違反 REQ-308 AC-308-06「排入 `/clear`、`after` → `after` 的請求不含先前對話」、Q8 與 FR-308-04「與前後訊息維持輸入順序」。修正方向：遇到切換會話的命令（`/clear`、`/reset`、`/new`、`/resume`、`/teleport`）即停止取件，其後訊息留在佇列；`/compact` 維持可越過（AC-308-12）。補一項含工具執行的 `/clear`、`after` 測試。

上述結果由程式碼路徑推得（本審查只讀，未實際執行）。其餘核對：`run` 與 `run_streaming` 均在整批工具結束後送出；訊息經 `push_user_message` 寫入會話紀錄；中途因工具錯誤結束時訊息仍留在佇列；`scripts/module-baseline.json` 只下修。

**備註：**
- 回合中送出的路徑直接用 `item.text`（input_queue.rs:250），未經 `expand_placeholders`；手動輸入的 `[Pasted text #N +M lines]` 字樣不會還原，回合結束路徑則會還原。
- AC-308-14（`--resume` 後訊息與順序不變）沒有對應測試；依程式碼路徑判斷成立。
- input_queue.rs:7 的註解「佇列只由監看執行緒與主迴圈修改，兩者不會同時進行」已過時，回合中主迴圈端現在也會取件（有 Mutex 保護）。
- `/model` 排在訊息之前時，該訊息同樣會由舊模型處理；FR-308-10 未規定，建議 SA 一併釐清。
