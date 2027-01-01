**Task ID:** PR-1204-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-245 的 PR #1204（swe 分支 `D-245-swe-20262895`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 5abb916d09bd3dde4ca69239f0c823065b7142bc
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1204/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-245 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-245-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1204/PR.diff | 44／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1204/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1204/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `5abb916d09bd3dde4ca69239f0c823065b7142bc`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1204-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 5abb916d09bd3dde4ca69239f0c823065b7142bc
**Review：** PASS

判定摘要：PR #1204（D-245-swe-20262895，head 5abb916d09）共 3 檔 44 行新增，皆與任務相關：docs/notes/swe/D-245.md 補記 Redo 結果；proxy_guard.rs 修正 invalid_proxy；proxy_guard/tests.rs 新增 K5 整合測試。

核對 REQ-327 / AC-327-09（FR-327-09 K5）：ALL_PROXY 指向 DNS 無法解析的主機時，`choose()` 仍回 `Choice::Use("ALL_PROXY")`（不直連、不觸發 K5b/K5c 優先序），`Resolver` 於該主機 DNS 失敗時回 `InvalidProxy { name: "ALL_PROXY", reason: Url }`（proxy_guard.rs:318-323）；`invalid_proxy()` 先下cast 錯誤本身再走 source 鏈（proxy_guard.rs:28-30），可回收該錯誤，不會被包成可重試的 `TransportError`，因此不重試；`describe_error()` 回 `ALL_PROXY is not a valid proxy URL; use the form http://proxy.example.com:8080 (no request was sent)`（proxy_guard.rs:44-48），含變數名與正確格式，不含主機與帳密。新增測試 `dns_unresolvable_all_proxy_reports_variable_without_retry` 以 `client_builder()`（與 ommd 實際相同路徑）驗證以上各點，並檢查 `ClientTimeouts::describe` 包出的錯誤可 downcast 為 `InvalidProxy` 而非 `TransportError`（client_timeouts.rs:82-84）。P5/P6/P6n/V/K5b/K5c 未變更，由既有 `choose_table` 與 `blocked_requests_report_the_variable` 覆蓋。

自動檢查：無 crates/ 外的 .rs 檔、無重複巢狀目錄、無備份／暫存檔、無衝突標記、無 scripts/hooks/.claude/.github/AGENTS.md 改動、無資源類／策略面路徑、無疑似憑證。

備註：
- 新測試以 `std::env::set_var` 寫入真實 ALL_PROXY，測試結束以 `remove_var` 還原；panic 時會殘留環境變數，但 crate 內其他測試皆用 mock env，或 client_builder 僅讀逾時變數，無衝突，屬可接受。
- 本判定未以「測試會失敗」作 FAIL 理由：CI 結果於本環境不可得；程式邏輯與 REQ/AC 已逐條核對一致，且 merge 平台自評 `cargo test -p oh-my-moda-model --lib proxy_guard：11 passed`。
