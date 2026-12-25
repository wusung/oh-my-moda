**Task ID:** D-245（AC-327-09 K5；FR-327-09、OQ-3 裁決）
**來源：** 驗收實測 D-245（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-245.md`）：K5 FAIL；P5、P6、P6n、V、K5b、K5c PASS；K5-https SKIP（harness 限制）
**Triage 日期：** 2026-12-26
**Backlog 狀態：** D-245 為 Deployed（PR #772，00578c6ea，歸 v0.11.0）。本次為部署後的驗收缺陷，PM 需改回 In Progress 或登錄新 defect（見派工）。

## 判定

**需修。** 分類：實作缺陷。兩項：(1) 錯誤訊息缺 `ALL_PROXY` 與正確格式；(2) 代理主機 DNS 失敗時重試 10 次（約 3 分鐘），與 `invalid_proxy` 已定的「不重試」設計不一致。

## 根因（程式碼讀取，未實跑）

1. **走錯分支：** `crates/oh-my-moda-model/src/tls/proxy_guard.rs` `apply()`（約 `:72-83`）在 `reqwest_reads_all()` 為真時原樣返回 builder，由 `reqwest` 自行讀取 `ALL_PROXY`。QA 的 K5 值 `http://u245:pw245@nohost-d245.invalid:3128` 格式正確，所以不走 `Blocked`／`Resolver`（`:` `Resolver` 只處理格式錯誤的變數）。
2. **結果：** 代理主機的 DNS 失敗是一般 `reqwest` 連線錯誤，`invalid_proxy()`（`:44`）找不到 `InvalidProxy`，`describe_error()` 與 `request_error()` 退回 `reqwest` 原文。訊息只有 `request to 127.0.0.1 failed … dns error`，沒有變數名，也沒有格式提示。
3. **重試：** 一般連線錯誤進入 `crates/oh-my-moda-model/src/retry.rs` 的重試路徑，10 次後 `gave up after 10 retries`。`proxy_guard.rs` 的 `invalid_proxy` 註解已寫明「這類失敗不應重試」，但 DNS 失敗的代理不在此類。
4. **規格依據：** AC-327-09 K5 要求「訊息含 `ALL_PROXY` 與正確格式」，且「端點與代理都收到 0 個請求」（代理紀錄 0 筆，符合）。REQ-327 OQ-3 裁決「請求時失敗，不改為直接連線」（符合）。REQ 表格 K5 列寫「請求失敗（`ENOTFOUND`）」，但 AC 的訊息要求不因此放寬。
5. **與 CC 的比對：** 本機無 CC 對照，未做。

## 不改的部分

- 啟動時不結束（OQ-3 裁決）：`ALL_PROXY` 不加入 `STARTUP_PROXY_VARS`。
- K5b、K5c 行為不變。
- 訊息不含變數的值（主機名稱也是值的一部分，不得放入訊息）。

## 修正方向（triage 裁定，技術細節由 swe 定）

- **訊息：** 代理主機的解析失敗時，錯誤文字包含變數名（`ALL_PROXY`）與正確格式（`http://proxy.example.com:8080`），寫明「no request was sent」或等效說明，不含主機與帳號密碼。例：`ALL_PROXY: cannot reach the proxy host (name lookup failed); use the form http://proxy.example.com:8080 (no request was sent)`。
- **不重試：** 要經過某個代理變數的請求，若失敗原因是該代理主機無法解析，視同 `InvalidProxy`，不進入重試。實作可沿用 `Resolver` 的思路：對代理變數中的主機包裝 `lookup_host` 錯誤，回傳可 downcast 的 `InvalidProxy`；需注意 `apply()` 目前在 `reqwest_reads_all` 為真時不安裝 `Resolver`，swe 須調整分支，但不得改變格式正確、可解析代理的行為。
- **NO_PROXY 與其他代理：** K5b（NO_PROXY 涵蓋端點）與 K5c（`HTTP_PROXY` 可用）行為不變。

## 驗證（swe 必做，貼實跑輸出）

1. 單元測試：`ALL_PROXY` 代理主機 DNS 失敗 → 錯誤含 `ALL_PROXY` 與正確格式、不含主機與密碼、請求不重試（重試次數 0）。`HTTPS_PROXY` 同一路徑的測試一併補。
2. K5b、K5c、P5、P6、P6n、V 不退步。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
4. 交 qa 重跑 `tests/acceptance/D-245.sh`：K5 PASS（http 端點半邊）；K5-https 仍 SKIP 或由 PM 另授權。

## 疑點（不納入本次修正，記錄）

- QA 觀察 `HTTPS_PROXY` 格式正確但 DNS 失敗、端點為 http 時直接連線成功。這是 HTTPS_PROXY 不適用於 http 端點的正常結果，不違反 P6（格式錯誤）。P6 定義「無法解析」是否包含 DNS 失敗，請 PM 於 REQ-327 明確寫入；本單的修正範圍只限 `ALL_PROXY`（K5）與同路徑的 DNS 失敗。

## 派工

- verify-fail：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-245-verify-fail.md`（`**分類：** 實作缺陷`）。推進器依 verify-fail 規則開 dev-N，在 D-245 原分支修。
- swe 名額滿時由推進器排隊。
- PM：D-245 狀態改回 In Progress 或登錄新 defect，依據本單。

## Reply

- 決定：需修，實作缺陷；修正方向如上。
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-245-verify-fail.md`。
- 未實跑：本次未執行 `cargo` 或 `tests/acceptance/D-245.sh`；根因為程式碼讀取結果，以 swe 實跑與 qa 重驗為準。
- 延遲：3 分鐘重試屬不重試規則的結果，不另行設定重試上限。
