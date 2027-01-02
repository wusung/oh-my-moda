**Task ID:** PR-1234-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-181 的 PR #1234（swe 分支 `SA-181-swe-20263046`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** d6fd40245287b60c5507c1b7ebabd90b1a721f8f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-181 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/PR.diff | 925／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `d6fd40245287b60c5507c1b7ebabd90b1a721f8f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1234-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d6fd40245287b60c5507c1b7ebabd90b1a721f8f
**Review：** FAIL

- SA-181｜實作缺陷｜FR-181-07／OQ-4（project／project-local 層的 apiKeyHelper 一律不得執行）與 AC-181-08(a) 未達成：設定合併採「第一個非 null 者勝」取值（oh-my-moda/crates/oh-my-moda-config/src/settings/layer_merge.rs:97-103，base 已有非 null 時保留 base，後層不覆蓋），來源卻由最高層記錄且 null 也算已設定（同 model_origins.rs:50-56 `record` 用 `has_path`，null 鍵也會寫入來源）。狀態：user 層未設 apiKeyHelper、project 層設 `"apiKeyHelper": "<任意命令>"`、--settings(custom) 層設 `"apiKeyHelper": null` → 合併值取 project 的命令，來源記為 custom → `ApiKeyHelper` 的 `source_layer="custom"` → `layer_allows("custom")` 為 true → helper 執行 project 層的任意命令（任意指令執行，也是憑證外洩面）。未依 lead 重審（handoff/SA-181-swe-20263046.md 第 1 項）改為「project/local 層在 record 與合併前移除此鍵並印警告；其餘層以高層覆蓋，且值與來源取自同一層」。
- SA-181｜實作缺陷｜NFR-181-04（未設 apiKeyHelper 時結果必須與現行版本一致）未達成：oh-my-moda/crates/oh-my-moda-config/src/credentials.rs:612 段 C 將 `MODA_API_KEY` 加入所有供應商的候選（先前僅 default/moda 供應商的 env_vars 含 MODA_KEY_VAR；現已移除 `.chain([key_policy::MODA_KEY_VAR])`），非 moda 供應商 env 設 MODA_API_KEY 時會誤取 MODA_API_KEY；另 setup-token 被排在 MODA_API_KEY 之前（段 A `.chain(setup.into_iter())` 在段 C MODA 之前，credentials.rs:153-166 與 612），與 main 對 moda 供應商的既有順序相反。

摘要：head d6fd402452 的可見修正（doctor.rs 補 `AccessDenied::Other` 比對；api_key_helper.rs 快取 Debug 改手動遮蔽）與作者自判的 cargo check／quick_test（4 passed, 0 failed）／module_lint 均通過，但上述兩項可複現缺陷（第一項為安全缺陷）未修；lead 重審仍未完成的文件遷移（apiKeyHelper 文件應寫 repo 根 docs/usage.md 並還原 oh-my-moda/docs/usage.md stub；AC-181-10 的 `--help` 條目亦未見於 diff）與 callsite lint 登記，同樣未見於本 diff。判 FAIL，退回 SA-181-swe-20263046 修正後重推。

**備註：**
- api_key_helper.rs 逾時路徑：timeout 時若背景執行緒已取出 child，`g.take()` 拿到 None，`c.kill()`／`killpg` 不執行；背景執行緒續在 `wait_with_output` 並於 `child.take().expect("child taken")` panic（被 `let _ = _handle.join()` 吞掉）。呼叫端仍於 30 秒回 `HelperError::Timeout`，不阻塞請求路徑，列為品質建議而非阻斷缺陷（oh-my-moda/crates/oh-my-moda-config/src/api_key_helper.rs:318-346）。
- 失敗結果快取整段 TTL（write_error，api_key_helper.rs:366-371）：lead 重審第 5 項要求「失敗結果只給同時排隊者，不得快取整個 TTL」。REQ-181 FR-181-10 僅要求同一快取週期內的排隊請求共享失敗，未明文禁止整段 TTL 快取，故不列為 FAIL，建議依 lead 裁決調整。
- 文件位置：本 PR 改寫 oh-my-moda/docs/usage.md（該檔自稱「正本在 repo 根目錄的 docs/usage.md」），repo 根 docs/usage.md 未變；AC-181-10 的 `--help` 條目亦未見於 diff。建議依 lead 重審第 7 項遷移文件並補 `--help`。
- CI：作者自判 cargo check --workspace、quick_test（4 passed, 0 failed）、module_lint 均通過；windows-build 本機不可驗證，以 CI 結果為準，本審查未獨立執行 CI，不以此列為 FAIL。callsite lint 登記（lead 重審第 6 項）diff 中未見，列為備查。
- AC-181-01／08／09 需 fake server HTTP 整合測試，merge 單已列為後續任務（無 fake server 基礎設施），不在本 PR 強制範圍，不列為 FAIL。
