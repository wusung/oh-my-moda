**Task ID:** PR-1040-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-376 的 PR #1040（swe 分支 `SA-376-swe-20262700`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** fd9108d6edd5c8b2ef87ee4f855f8bf8e173136b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1040/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-376 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-376-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1040/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1040/PR.part-01.diff | 1361／145 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1040/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1040/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `fd9108d6edd5c8b2ef87ee4f855f8bf8e173136b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1040-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** fd9108d6edd5c8b2ef87ee4f855f8bf8e173136b
**Review：** PASS

全部讀完 PR.part-00.diff／PR.part-01.diff（22 檔、1361＋／145－）、SA-376 合併單與 REQ-327 規格。判定說明如下。

**符合性**
- 範圍正確：僅實作 REQ-327 第 1 批（FR-327-03、04 CA 憑證來源；FR-327-07～10 代理選擇；FR-327-11、12 CA 錯誤提示與 debug log）。FR-327-05、06（mTLS）、FR-327-13（`/status`）、FR-327-14（串流結尾）屬第 2 批，合併單已說明維持 In Progress，未在此 PR 實作，正確。
- 代理：`proxy_guard.rs` 對 http／https 端點使用同一個代理，依 `https_proxy`、`HTTPS_PROXY`、`http_proxy`、`HTTP_PROXY` 順序，再看 `all_proxy`／`ALL_PROXY`；小寫優先；`SCHEMES` 僅保留 `http`、`https`，`socks5`／`SOCKS5`／`ftp` 皆回報 `InvalidProxy`（Reason::Protocol）而非直接連線；無效網址回報 Reason::Url；`NO_PROXY` 接受逗號與空白、loopback 無例外；選 Direct 時呼叫 `no_proxy()`，否則 reqwest 會自行讀 ALL_PROXY。
- CA：`roots.rs` 由系統憑證、附帶 Mozilla 憑證（webpki-root-certs）、`NODE_EXTRA_CA_CERTS` 組成信任清單；`CLAUDE_CODE_CERT_STORE` 選 system／bundled，無法辨識的值警告並略過；僅選 system 且無可用憑證時回退 bundled；重複 DER 去重；`ca_hint.rs` 在 UnknownIssuer 時提示 NODE_EXTRA_CA_CERTS，透過 io::Error::get_ref() 穿透包裝層。
- 啟動提示：`network_notice.rs` 印到 stderr，訊息不含變數值；`proxy_check.rs` 在驗證通過後印出提示。
- 測試：sa376_proxy.rs（P1～P8、K1～K11、L1～L4）、sa376_ca.rs（T1～T8）、sa376_support.rs、network_notice／ca_hint／roots／proxy_guard 單元測試；d116／d267 補 `NO_PROXY=127.0.0.1`；CI 0 失敗（頭版失敗已於後續 commit 修正）。

**核對項目（無發現缺陷）**
- 無 crates/ 外的 .rs、無巢狀重複目錄、無備份／暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 變更、無憑證、無資源類路徑（與 checks.md 一致）。
- 文件 docs/usage.md 正確反映 v0.12.0 行為（移除「v0.8.0 起直接連線」的舊說法，改為 v0.12.0 代理規則；CA 章節新增 NODE_EXTRA_CA_CERTS 與 CLAUDE_CODE_CERT_STORE 說明；保留 REQ-255 CA 政策）。

**備註：**
- `client_timeouts.rs`：`error_chain(e)` 與 ca_hint 都用 `&*e`，若 `e` 是 reqwest::Error，源頭鏈已被 describe_error 讀取，重複遍歷不改變結果，屬既有模式，非新缺陷。
- `roots.rs`：`roots()` 中不合格的系統憑證仍留在清單，由 verifier 排除並說明原因，符合設計意圖。
- `proxy_guard/tests.rs` 中 `unresolvable_proxy_host_is_reported_without_retry` 訊息斷言含 `http://proxy.example.com:8080`（範例格式，非實際值），無憂慮。
- 本單不修改任何程式碼；判定僅決定合入與否。合併由 platform 以 merge commit 合併（非資源／策略路徑）。
