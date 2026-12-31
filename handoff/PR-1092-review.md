**Task ID:** PR-1092-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-376 的 PR #1092（swe 分支 `SA-376-swe-20262759`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 090be4c21a1c457fe4cf6896b7eaeb742dddb841
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1092/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-376 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-376-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1092/PR.diff | 1075／31 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1092/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1092/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `090be4c21a1c457fe4cf6896b7eaeb742dddb841`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1092-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 090be4c21a1c457fe4cf6896b7eaeb742dddb841
**Review：** PASS

本批僅 SA-376 一項。已逐條核對 FR-327-05、FR-327-06、NFR-327-01／02 與 AC-327-04／05／06／11：mTLS 憑證／私鑰載入與 PKCS#8 加密解密（client_identity.rs）、兩變數缺一／不相符／讀取失敗／密碼錯誤的問題文字（connection_hint.rs、describe_error）、重試前重新讀取且新檔不可用時保留原憑證（retry.rs）、設有憑證時停用 TLS 續用（tls.rs config_with_roots）、密碼不入子程序而兩路徑變數照常傳遞（SENSITIVE_ENV_VARS 僅加 PASSPHRASE；d116 預期清單）、debug log 僅路徑／載入狀態不洩密（client_identity_summary、assert_no_secret）。t1～t11 與 t8～t10 與單元測試分別覆對應 AC，無明顯正確性缺陷、無刪除既有行為（未設憑證時仍 with_no_client_auth）、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無備份暫存檔、無巢狀重複目錄、無 crates/ 外會編譯的 .rs；credential scan 命中為變數名稱與 PEM 標頭字串，非實際密鑰或密碼。

**備註：**
- REQ-327-02 語「FR-327-05 的三個變數與 CLAUDE_CODE_CERT_STORE 加入該清單」：既有 codebase 中專案／local settings env 整段不生效（SA-320，merge.rs），兩路徑變數又須照常傳入子程序（FR-327-05），故僅將 PASSPHRASE 列入 SENSITIVE_ENV_VARS；本批未動此設計，非本批缺陷。
- AC-327-11「已信任 → 套用」：專案層 env 本來即不入行程環境（SA-320），本批測試僅驗證使用者層 settings.env 套用、專案層不套用（only_user_settings_env_can_set_the_paths）；跨 SA-320 的信任層行為非本批改動範圍。
- 自動檢查列出的 docs/usage.md:4650 與 client_identity.rs:26／28／182 為變數名稱與 "-----BEGIN ENCRYPTED PRIVATE KEY-----" 標頭字串，非實際憑證或密碼，不列為憑證問題。
- 合併單所述 CI／quick-test 已於同一 head 跑過 sa376_ 整合測試，故不以測試可能失敗作 FAIL 理由。
