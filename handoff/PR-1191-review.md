**Task ID:** PR-1191-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-414 的 PR #1191（swe 分支 `D-414-swe-20262788`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 36bf97910d535238ea4f23dab2c194a8df811474
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-414 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-414-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/PR.diff | 829／37 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1191/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `36bf97910d535238ea4f23dab2c194a8df811474`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1191-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 36bf97910d535238ea4f23dab2c194a8df811474
**Review：** PASS

D-414：managed 設定損毀時中止啟動，全部驗收條件已落實：
- managed 檔讀不到、非合法 JSON、頂層非物件，或 `deniedModels` 型別無法解讀（數字／布林／物件）→ 結束碼 1 中止，stderr 僅印路徑與鍵名／行列，不印檔案內容；`--safe-mode`／`--bare` 同樣中止（`setup/managed_gate.rs`、`managed_policy.rs`、`main.rs`）。
- `--version`（main.rs 已在閘門前結束）／`--help`（clap 處理）可用；`update`／`install`／`doctor` 經 `can_recover` 繞過，`doctor` 損毀時印出「managed 設定 <路徑>：<原因>（ommd 不會啟動）」並以 0 結束（`version_gate.rs`、`managed_gate.rs`）。
- 限制類鍵型別錯誤取最嚴格值並警告、照常啟動；`availableModels` 型別錯誤／`[]`／null 變空清單、只剩管理者預設模型（`model.name`、`env.OMMD_MODEL`，已別名展開）；`deniedModels` 字串視為單一項目陣列（`managed_policy.rs`、`policy_layers.rs`、`provider/policy.rs`）。
- managed 僅在啟動讀一次並存快照（`OnceLock`），`link_registry`／`managed_path` 的讀取改問快照，執行中改檔不生效。
- 使用者層／專案層設定檔損毀行為未變（`d179` ac15 改用兩個使用者層檔並保留 `assert_blocked`；`sa359` 僅在 managed 損毀時改為 code 1）。
- 新增 `d414_managed_abort.rs`（中止、不可讀路徑、鍵型別、`availableModels`、`doctor`/`--version` 仍可執行、`--bg` 與 `mcp add` 不留紀錄）及 `managed_policy`／`policy_layers` 單元測試；CI `d414_` 6 項、`d179_` 11 項皆 PASS；本地 `cargo check --tests` QUICK PASS。文件方面 `docs/usage.md` 與新增 `docs/notes/swe/D-414.md` 已同步說明。

備註：
- `doctor_warnings()` 會重新解析（已安裝且已清理的快照內容），因此型別錯誤警告不會在 `doctor` 中重複列出；此類警告僅於啟動時由 `exit_if_broken` 印出，與 `doctor.rs` 註解略有出入，非 AC 缺失。
- `deniedModels` 為混合陣列（如 `[1, "m1"]`）時僅保留字串項目並警告而不中止，FR-164-10 未明定此情形，屬實作取捨。
