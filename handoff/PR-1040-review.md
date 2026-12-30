**Task ID:** PR-1040-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-376 的 PR #1040（swe 分支 `SA-376-swe-20262700`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 54b1c548ebf2fcd17c13864edfdb56ecc111d592
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1040/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-376 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-376-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1040/PR.diff | 1043／138 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1040/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1040/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `54b1c548ebf2fcd17c13864edfdb56ecc111d592`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1040-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 54b1c548ebf2fcd17c13864edfdb56ecc111d592
**Review：** FAIL
- SA-376｜實作缺陷｜oh-my-moda/crates/oh-my-moda-model/src/tls/proxy_guard.rs `request_error`（新第 114 行）：`anyhow::Error::new(error).context(desc)` —— `anyhow::Error` 沒有 `.context` 方法（該方法來自 `anyhow::Context`，且僅對 `Result<T, E>` 實作），而該檔案 import 區（第 7～13 行）未匯入 `anyhow::Context`，diff 亦未補 → `cargo check -p oh-my-moda-model` 編譯失敗，未達成驗收條件「cargo check -p oh-my-moda-model 通過（無錯誤，僅 workspace 未使用 dependency 警告）」。

其餘改動（代理選擇由 ommd 統一做出，不分端點協定；NO_PROXY 以逗號或空白分隔，`*` 表示全部；socks* 判定為協定不支援並封鎖，不回退至其他變數，不改為直接連線；CLAUDE_CODE_CERT_STORE／NODE_EXTRA_CA_CERTS CA 來源；NODE_TLS_REJECT_UNAUTHORIZED=0 只警告不解除驗證；ca_hint 沿 error 鏈偵測 UnknownIssuer 並加提示）已依 REQ-327 FR-327-03/04、07～11 與 OQ-1 實作，單元測試與 sa376_proxy 整合測試亦已依新 API 改寫；checks.md 自動檢查無巢狀重複目錄、備份暫存檔、衝突標記、scripts／hooks／.claude／.github／AGENTS.md 改動與可疑憑證。因上述編譯錯誤，未能確認測試通過，d245_（17 列）／d145_（68 列）／sa261_（TLS CA 政策）等 AC 項須待編譯修正後以 CI 結果為準。

**備註：**
- roots.rs 呼叫 `CertificateDer::pem_slice_iter(&bytes)` 與 `webpki::anchor_from_trusted_cert(&der)`；本端無 Rust toolchain，無法以 `cargo check -p oh-my-moda-model` 驗證這兩個 API 在 rustls 0.23.49 / 已鎖定版本中是否存在，建議重推前先確認編譯通過。
- proxy_guard.rs `Resolver::resolve` 對每次 DNS 解析都會以 `all_invalid_proxies()`（16 組無效代理）比對，屬效能取捨，非缺陷。
