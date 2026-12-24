**Task ID:** PR-797-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-017 的 PR #797（swe 分支 `SA-017-swe-20262361`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e491639aa38bbf6e664a6fb1b82490edfcc925b0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-017 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-017-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/PR.part-01.diff | 730／410 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-797/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e491639aa38bbf6e664a6fb1b82490edfcc925b0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-797-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e491639aa38bbf6e664a6fb1b82490edfcc925b0
**Review：** FAIL
- SA-017｜需求待釐清｜AC-016-11 以 Stop 取代 SessionStart 驗證且未列入待確認項；AC-016-09 的 init 檢查過濾資源工具，與 AC 原文不符；AC-016-04 的 PM 裁決依據在 REQ-016 中找不到；REQ-050 第 1 批 AC-050-04 未實作也未驗收。

判定依據：實作路徑與 AC-016-01～03、05～08、10，AC-050-01～03、05、12 對應的程式與測試一致；diff 中未發現邏輯錯誤、於使用者輸入 panic／unwrap、吞錯、刪除既有行為、憑證或備份檔。未執行 cargo test，測試結果以交接單所述為準（4512 passed）。FAIL 的理由全在需求面，須 PM 或 lead 裁決後才能定稿：第一，AC-016-11 原文用 SessionStart，ommd 不支援該事件，改用 Stop 屬 AC 變更，交接單未列為待確認項，依 swe 自身教訓應先經 PM 核准。第二，AC-016-09 首項要求 `--tools ""` 的 init「只有該 MCP 工具」，現行測試先濾掉 ListMcpResourcesTool 與 ReadMcpResourceTool 才比對；需 PM 裁定資源工具是否屬「該 MCP 工具」，裁定後測試應依裁定改寫，不應以過濾掩蓋。第三，AC-016-04 的別名行為依 REQ-016 OQ-1，該節原文為「建議」，未見 2026-12-20 的裁決紀錄；需 PM 補上裁決或確認採用。第四，AC-050-04 屬 REQ-050 第 1 批，本 PR 以「ommd 無 skill 內嵌 shell 路徑」為由未驗收；需 PM 裁定改寫為不適用，或補測試。第五（需文件化，不列為缺陷）：`--tools` 改為 `num_args = 1..` 後，`--tools Read "prompt"` 會把尾隨 prompt 吞為工具名，未知名稱又靜默忽略，prompt 無聲消失；d182 測試改為 `--tools=fs` 即為此現象。AC-016-03 要求空白分隔的多值形式，故屬規格內取捨，但 `docs/usage.md` 未記載此限制。
