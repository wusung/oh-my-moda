**Task ID:** PR-1194-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-445 的 PR #1194（swe 分支 `D-445-swe-20262796`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** aeadd16527e2d6528f51d0bec910416cf9692cd6
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1194/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-445 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-445-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1194/PR.diff | 124／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1194/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1194/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `aeadd16527e2d6528f51d0bec910416cf9692cd6`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1194-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** aeadd16527e2d6528f51d0bec910416cf9692cd6
**Review：** PASS

判定摘要：D-445（PR #1194）符合合併單驗收條件。`run()` 入口（`build_agent` 之後、`resolve_git_source` 之前）新增 `reject_parent_dir_source(&plugin)`：來源 `..`、`a/..`、`../..`、`../`（`Path::new(&plugin).components().last()` 為 `Component::ParentDir`）於任何 clone、下載、搬檔、寫 registry 之前，以 `Error: PLG_INSTALL_NAME …` 與結束碼 1 拒絕；`.`、`./x`、`../x` 維持現行。呼叫點位於 `run()` 入口，新函式接在 `display_name` 之後（install.rs `run()` / `reject_parent_dir_source`）。`reject_bad_name` 未改動，符合合併單說明（它收到解析後的目錄名稱，看不到原始 `..`）。
新增測試 `tests/it/d445_plugin_install_dotdot.rs` 兩項：四種 `..` 來源斷言 exit 1、stderr 含 `PLG_INSTALL_NAME`、registry 不變；對照 `.`、`a`、`../x`、`./x` 安裝成功並登記 registry。合併單記錄同 head CI 已顯示 d445_ 2 項通過（run 53052784187）、sa063_ 7 項通過（run 53053133046），不以「測試會失敗」作 FAIL 理由。`docs/usage.md` 與新增 `docs/notes/swe/D-445.md` 已同步說明行為；無巢狀重複目錄、備份／暫存檔、衝突標記；未改動 scripts／hooks／.claude／.github／AGENTS.md；本 PR 未引用 REQ 編號，以 D-445 合併單驗收說明為準。checks.md 標示的 docs/usage.md:4845 private-key 與此 diff 無關（改動僅於第 715 行附近），為既存行，不計入本判定。

備註：
- `reject_parent_dir_source` 置於 `build_agent` 之後呼叫：build_agent 不執行 clone/安裝，不影響「不 clone、不下載、不搬檔、不寫 registry」要件；此為合併單敲定的入口定義。
- 僅拒絕來源路徑最後一段為 `..`；`..` 作為中段（如 `x/..`）不拒絕，與規格「最後一段」一致。
