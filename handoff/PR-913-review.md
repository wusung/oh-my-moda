**Task ID:** PR-913-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-109 的 PR #913（swe 分支 `D-109-swe-20262541`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** b3453cd17bf1b6f412c4c5ff74b9386294c68553
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-913/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-109 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-913/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-913/PR.part-01.diff | 2168／113 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-913/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-913/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `b3453cd17bf1b6f412c4c5ff74b9386294c68553`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-913-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** b3453cd17bf1b6f412c4c5ff74b9386294c68553
**Review：** PASS

任務 D-109（PR #913）實作 REQ-168 C 節（FR-168-27／28，AC-168-34～40）斷線保留與重送。已讀完 checks.md、files.txt、D-109 合併單與全部兩段 diff。核對結果：以 `Output::Started`（任一區塊已完成：文字、thinking、tool_use）為不重送門檻（sse.rs `completed_blocks`、retry.rs `Output::PartialText`、budget.rs 僅連線中斷才重送 PartialText）；`Output::Started` 且連線中斷時以 `preserved_output_of` 保留已完成區塊與部分文字、`interruption_notice` 產生通知，不重送亦不切換 fallback（loop_.rs `generate_with_preserved`／`handle_preserved_or_error`，sse_end.rs `is_interruption`）；部分文字無區塊完成時僅連線中斷重送，被捨棄的部分文字不進入 messages 與 session 檔（loop_/preserved.rs、agent/cli d109 ac34 測試）；收到 `stop_reason` 後才中斷視為完整回應，不重送、不通知（sse.finish、AC-168-40、d109_completed_response）；`-p` 文字-only 自動續寫最多 3 次，用完以 `InterruptedOutput` 將最後一段文字印 stdout、通知印 stderr、非零結束（default.rs `print_failure`；default.rs::run 241→230 並同步 scripts/module-baseline.json）；互動模式以 `_internal_retrying`→`Restarted` 印 `(connection lost; response restarted)`，stream-json 不輸出該內部事件（live_reply observe／interrupted.rs on_raw，AC-168-35）。新增 d109 IT/pty 測試（agent 與 cli 各一支）與 sse_end、budget、live_reply 單元測試；CI 在 head b3453cd17 皆 PASS（含 agent --lib live_reply 重跑 52378360290），反證用 restart() 還原 commit 已互相抵銷。無與任務無關的改動、無備份／暫存檔、無衝突標記、無 crates/ 外非編譯的 .rs、無憑證；docs/notes/swe/D-109.md 為任務筆記，屬任務相關。

備註：
- `-p`／subagent 路徑在「已完成 tool_use 斷線後續寫」時，`show_preserved_notice` 僅於 `tool_events_visible`（互動模式 eprintln）顯示斷線通知（loop_.rs:303、loop_/preserved.rs:547-553）；`-p` 該時點不印 `Connection lost mid-response`，通知僅在續寫用完（AC-168-39）才出現。AC-168-37「並顯示」的適用模式未明確，視為設計取捨而非缺陷；若 lead 要求 `-p` 亦印，補於 CLI 失敗輸出路徑。
- `handle_text_only_preserved` 互動分支僅於 `extend_shown` 命中時 `println!` 通知（loop_/preserved.rs:537-539），記錄不命中時通知不印，屬邊界情況。
- part-01.diff 材料在 scripts/module-baseline.json 結尾處截斷（缺少相同 context 的結尾行），不影響判定；變動行 `default.rs::run` 241→230 已完整看到。
