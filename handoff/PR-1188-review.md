**Task ID:** PR-1188-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-350 的 PR #1188（swe 分支 `D-350-swe-20262788`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6903cc993ecd273b57c46f091dd8c9e4e4f179ee
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1188/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-350 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-350-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1188/PR.diff | 568／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1188/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1188/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6903cc993ecd273b57c46f091dd8c9e4e4f179ee`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1188-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 6903cc993ecd273b57c46f091dd8c9e4e4f179ee
**Review：** PASS

判定摘要：D-350（PR #1188，head 6903cc993ecd273b57c46f091dd8c9e4e4f179ee）全部讀完。新增零相依 crate oh-my-moda-out，以同名巨集覆蓋 print!/println!/eprint!/eprintln!，只忽略 BrokenPipe，其他寫入錯誤維持原本 panic 行為；`-p` 三種格式、--version、mcp list、render 等 flush 改用 ignore_broken_pipe；attach 跟隨與遠端控制 client 改用 exit_on_broken_pipe（讀端關閉即 exit 0）；tracing-subscriber 關閉 log_internal_errors；deny.toml 補 oh-my-moda-out MIT 說明。測試 d350_broken_pipe.rs 涵蓋 stdout/stderr 讀端關閉前、關閉中、關閉後，以及端點錯誤碼保留與會話／Stop hook 照常執行，與 D-350 合併單全部驗收條件一致；CI 在此 head 已顯示各 crate lib 測試與全部 7 項 d350_ 測試通過，故不以測試結果列為 FAIL。無 REQ 編號對應的需求文件，不另檢查 REQ AC。未刪除既有行為、未改動 scripts／hooks/.claude/.github/AGENTS.md、無備份暫存檔、無巢狀重複目錄、無 crates/ 外 .rs、無新增憑證（docs/usage.md:4847 private-key 為既有文件文字）。

備註：
- oh-my-moda-out 巨集採 #[cfg(not(test))]，測試建置保留標準巨集，輸出擷取有效；std::println! 等完整路徑呼叫會繞過，已於 docs/notes/swe/D-350.md 註明，屬已知限制而非本 PR 缺陷。
- exit_on_broken_pipe 用 std::process::exit(0) 略過解構函式，僅用於 attach 跟隨與遠端控制 client 這類無終點輸出，符合「讀端關閉即以 0 結束」設計，非缺陷。
- oh-my-moda-skills 未加 extern crate，經確認該 crate 無 print/println/eprint/eprintln/flush/stdout/stderr 呼叫，不需覆蓋。
- tests/it/main.rs 同批加入多列 // d3xx / // saxxx 分隔註解與 mod d350_broken_pipe，屬測試清單整理，不影響編譯與行為。
