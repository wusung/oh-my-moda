**Task ID:** PR-1234-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-181 的 PR #1234（swe 分支 `SA-181-swe-20263046`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fed5679ad724ea1b9e9d47e9c7b523ec3ac60140
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-181 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-181-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/PR.diff | 1106／41 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1234/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `fed5679ad724ea1b9e9d47e9c7b523ec3ac60140`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1234-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fed5679ad724ea1b9e9d47e9c7b523ec3ac60140
**Review：** PASS

SA-181 diff（17 檔，1106＋／41－）全部讀完；CI 已於同 head 顯示 quick_test PASS（oh-my-moda-config --lib sa181_、tests/it sa181_、oh-my-moda-cli tests/it d145_env_keys、d242_key_endpoint）並 module_lint OK，故不以測試編譯或失敗作為 FAIL 理由。核對 REQ-181 與合併單驗收條件：settings 新增 `apiKeyHelper` 並寫入 docs/usage.md（AC-181-10；FR-181-11）；僅 managed / user / custom（OMD_SETTINGS_FILE）層執行，project / project-local 在讀取該層前移除並印 `apiKeyHelper ignored (project-scoped source requires trust)`（FR-181-07、OQ-4）；憑證鏈 model.api_key → ANTHROPIC_AUTH_TOKEN → ANTHROPIC_API_KEY → apiKeyHelper → MODA_API_KEY，helper 失敗不落回 MODA_API_KEY（FR-181-08、NFR-181-04）；記憶體快取預設 5 分鐘，CLAUDE_CODE_API_KEY_HELPER_TTL_MS 接受科學記號與底線，超出 u64 範圍回預設值不 panic（FR-181-03）；3 次嘗試、固定 100ms 間隔、30 秒以 process group（setsid + killpg SIGKILL，含孫行程）結束，錯誤訊息含 apiKeyHelper 與失敗類別且不印 helper 輸出（FR-181-05、NFR-181-03／05）；逾時超過 10 秒印慢速警告（FR-181-06）；debug log 記錄原因／層級／耗時／結果，HelperCache 與 ApiKeyHelper Debug 遮蔽憑證值（FR-181-09、NFR-181-01）；single-flight 執行鎖＋雙重檢查快取，失敗快取 5 秒與值 TTL 分開（FR-181-10）；Windows #[cfg(not(unix))] stub 回錯誤、不實作 cmd /c（FR-181-02、OQ-6）；doctor.rs 補 AccessDenied::Other 分支；scripts/callsites.json 補 config/api_key_helper.rs 啟動位置（1 次，FR-181-07）並與 main 合併 env/subprocess.rs 欄位計數（4），callsite-lint OK 58。無可重現缺陷、無未達成條款（本 PR 範圍內）、無憑證／資料遺失問題、無衝突標記殘留。

未達成條款：無（本 PR 範圍內）。FR-181-04（401/403/JWT 重跑）與 AC-181-11 依合併單明文留給 PR 2，不列為失敗；resolve_api_key_helper 已預留 _endpoint 參數（#[allow(dead_code)]）供 PR 2 使用。

備註：
- checks.md 列 docs/usage.md:4886（private-key）為可疑憑證，實為「代理」章節標題，非真實憑證，誤報，不列為問題。
- 本 PR 為 SA-181 重推（head 8bbe5fa810 與 main 合併後的 fed5679ad724），此次僅在 worktree 以 git merge main 解決 scripts/callsites.json 衝突（保留分支 api_key_helper.rs 啟動位置，採 main env/subprocess.rs 欄位計數），不新增行為變更；docs/notes/swe/SA-181.md 補第 5 節 swe-20263101 輪次筆記。
