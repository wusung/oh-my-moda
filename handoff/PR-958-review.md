**Task ID:** PR-958-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-336 的 PR #958（swe 分支 `SA-336-swe-20262585`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0f5b4d036b787bae939cbd9a372ead956ffd1ae7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-336 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-336-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/PR.part-03.diff | 3487／327 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `0f5b4d036b787bae939cbd9a372ead956ffd1ae7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-958-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0f5b4d036b787bae939cbd9a372ead956ffd1ae7
**Review：** PASS

SA-336 沙箱網路隔離（批次 1）：bwrap `--unshare-net`、沙箱內啟動程式與 SCM_RIGHTS listener、沙箱外 proxy（CONNECT / absolute-form、一連線一請求）、seccomp socket 過濾（x86_64/aarch64，其他架構警告不過濾）、工具結果被擋連線說明、settings 新增 deniedDomains／allowAllUnixSockets／strictAllowlist／allowManagedDomainsOnly、layer_merge 允許清單旗標與鎖定處理。全部 50 個檔案的 diff 已逐一讀完，CI 各組別已顯示 PASS（sa336_ 13 passed 1 ignored，d280_ 2 passed，sandbox --lib 42 passed，layer_merge --lib 82 passed，sa317_ 12 passed，module_lint OK 1242），與 REQ-073 / AC-073-02／10～12／13（註記由 lead 量測）與 NFR-073-01 相符；無合併衝突標記、無備份暫存檔、無 crates/ 外 .rs、無憑證寫入、未改 scripts／hooks／.claude／.github／AGENTS。

**備註：**
- NFR-073-01（每命令額外時間 ≤ 20 ms）與 AC-073-13（受限的 Ubuntu 實測）仍由 lead 以 PR 的 CI 執行檔量測／實測，筆記已註記「未量測（保留）」，不列為 FAIL。
- `socat` 已從可用性檢查與文件移除（pm 裁決），CI 已通過。
- `merge_candidates` lint 與 `windows-build` `PermissionMode` 參數已在 cd7ad427e 修正，CI 已通過。
