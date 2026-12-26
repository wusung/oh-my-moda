**Task ID:** PR-841-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-287 的 PR #841（swe 分支 `D-287-swe-20262453`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e2ff76c330ce39b94f5faaf0613f98314bdaa57e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-287 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-287-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/PR.diff | 163／20 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-841/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e2ff76c330ce39b94f5faaf0613f98314bdaa57e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-841-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** e2ff76c330ce39b94f5faaf0613f98314bdaa57e
**Review：** PASS

審查方式為靜態讀取，未執行任何建置或測試。登記的寫入端（`registry::dir()`）與讀取端（`current()`）共用 `registry_home()`，正式行為取 passwd 家目錄。workspace 已設 `resolver = "2"`，`test-registry-root` 僅由 cli 的 dev-dependency 啟用。分支內啟用 sandbox 的 cli 整合測試 spawn 點均已設 seam；main 上新增的 `d256_sandbox` 經 `sa314_support::Env` 啟動，合併後同樣帶 seam。

**備註：**
- `d226_sandbox_links.rs` 的 `the_registry_is_out_of_reach_inside_the_sandbox` 移除了搬移登記上層目錄的命令（原 `mv "$HOME/.local"`），未以 tempdir 的 `registry/.local` 重建，PR 說明也未列出。連結改寫情境與 `mv` 登記目錄本身仍有覆蓋。
- 未啟用 sandbox 的測試 spawn 點沒有設 seam，`current()` 會讀 passwd 家目錄下的真實登記（僅在 PermissionDenied 時才由 `make_reachable` 改權限）。屬讀取路徑，未發現寫入。
- uid 無 passwd 條目，或 passwd 家目錄不可用（例如指向非目錄）的環境，含可改寫連結的沙箱命令或全部沙箱命令可能被拒絕執行。此為裁決指定 passwd 家目錄的取捨，未實跑。
- release 建置與 resolver 2 下的非測試建置未在本機驗證，以 CI 的 `cargo build --workspace` 與 `cargo build --release --locked` 結果為準。
