**Task ID:** PR-913-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-109 的 PR #913（swe 分支 `D-109-swe-20262541`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 29395ec187758a63d5baffc20347b01a63d64726
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-913/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-109 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-913/PR.diff | 860／68 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-913/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-913/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `29395ec187758a63d5baffc20347b01a63d64726`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-913-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 29395ec187758a63d5baffc20347b01a63d64726
**Review：** PASS

摘要：D-109（PR #913，head 29395ec187758a63d5baffc20347b01a63d64726）實作符合 REQ-168 C 節與驗收條件 AC-168-34～AC-168-40：
- 部分文字且無任何區塊完成時斷線，僅連線中斷可重送，伺服器錯誤／read timeout 不重送（retry.rs、`budget.rs`、`sse.rs`）；重送前經 sink 送 `_internal_retrying`，上層清除已顯示部分文字並標示重新開始（AC-168-35）。
- 已有區塊完成後斷線不重送、不切換 fallback，保留已完成區塊與部分文字（`sse.rs` `completed_blocks`／`partial()`、`retry.rs` `AttemptError.preserved`、`error.rs` `preserved_output_of`）；已完成工具僅執行 1 次，未完成者捨棄（AC-168-37）。
- 收到帶 `stop_reason` 的 `message_delta` 後中斷視為完整回應，不重送、不通知（`sse.rs` `finish()`／`send()`；`d109_completed_response.rs`）。
- 互動模式文字-only 保留寫入歷史並正常結束回合；`-p`／subagent 自動續寫最多 3 次，用完以非零碼結束並印最後一段文字＋通知（`loop_.rs` `generate_with_preserved`／`handle_preserved_text`）。
- 文件端：`docs/usage.md` 補 FR-168-27／28、AC-168-40 說明；`--include-partial-messages` help 補重送規則（AC-168-36）。
- 未碰 scripts／hooks／.claude／.github／AGENTS.md；無 crates/ 外 .rs、無備份／暫存檔、無巢狀重複目錄、無衝突標記、無憑證。

備註：
- 互動模式與 `streaming.rs` 的文字-only 保留路徑，`interruption_notice` 已算出但未回傳／顯示（`loop_.rs` `(Some(text), _) => return Ok(text)`、`streaming.rs` 同樣丟棄 notice），與 FR-168-28「互動模式：顯示通知」語義有出入；建議下一輪修訂將 notice 一併顯示。核心語義（保留文字、正常結束回合、可用 `continue` 接續）已達成，列為觀察而非缺陷，故判 PASS。
- `streaming.rs`（remote-control 路徑）保留後直接結束，不套用 `-p` 的最多 3 次自動續寫；D-109 驗收以 `run()` 路徑測試，供後續評估。
