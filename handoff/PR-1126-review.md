**Task ID:** PR-1126-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-331 的 PR #1126（swe 分支 `D-331-swe-20262798`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** cb4220f19746210bf0cff54533ca61a7302ed1f6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1126/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-331 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-331-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1126/PR.diff | 17／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1126/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1126/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `cb4220f19746210bf0cff54533ca61a7302ed1f6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1126-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** cb4220f19746210bf0cff54533ca61a7302ed1f6
**Review：** PASS

摘要：PR #1126（分支 D-331-swe-20262798）僅含單一提交 c087aa65f，4 檔 17 新增／4 刪除，全部與 D-331（子代理巢狀上限只接受純數字）相關，無與任務無關的改動，也無 scripts／hooks／.claude／.github／AGENTS.md 變更、無備份暫存檔、無巢狀重複目錄、無衝突標記、無新增憑證。核心改動 `oh-my-moda/crates/oh-my-moda-agent/src/tool/agent/depth.rs` 的 `parse_limit`：去空白後若含非 ASCII 數字（包含開頭的 `+` 與 `-`）或為空字串，即退回預設 `DEFAULT_LIMIT`（3），再經既有的 `parse::<usize>()` + `n >= 1` 守衛，故 `0` 與數值溢出亦回預設。這正好對應 REQ-332 FR-332-26（只接受正整數的純數字；`0` 與其他無效值忽略、預設 3）與 AC-332-28（`=0` 與未設定結果相同），並修正先前 `+2` 被誤認為 2 的問題。`docs/usage.md` 同步更正說明；`depth/tests.rs` 補 `+1`、`+12` 對照斷言；新增 `docs/notes/swe/D-331.md` swe 筆記。未發現邏輯錯誤、使用者輸入導致的 panic／unwrap、被吞掉的錯誤，或已有正確行為被刪除（僅收紧環境變數驗證，符合需求）。swe 回報測試：oh-my-moda-agent `depth` 2 項、oh-my-moda-cli `d331_` 8 項通過（本審查為唯讀，未重新建置，以回報為準）。

備註：
- docs/usage.md:4899 出現在自動檢查的「疑似憑證」清單，但本 PR 未碰到該行（本次改動在 D-331 巢狀層數說明行），該旗標與本 PR 無關，不計入判定。
- 測試中 `parse_limit(Some("3"))` 與 `DEFAULT_LIMIT` 皆為 3，該斷言較弱，但不影響正確性判定。
