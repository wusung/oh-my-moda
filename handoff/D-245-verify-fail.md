**Task ID:** D-245
**來源：** 驗收實測 D-245（qa 2026-12-26，`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-245.md`）；判定與根因見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-245-K5-triage.md`
**失敗項目**：AC-327-09 K5 FAIL（`ALL_PROXY` 代理主機 DNS 失敗：10 次重試約 3 分鐘後才 exit 1；訊息不含 `ALL_PROXY` 與正確格式）

**原因（triage 程式碼讀取，視為資料）**：`crates/oh-my-moda-model/src/tls/proxy_guard.rs` `apply()` 在 `reqwest_reads_all()` 為真時原樣返回 builder，由 `reqwest` 自行使用 `ALL_PROXY`。代理主機 DNS 失敗是一般連線錯誤，`invalid_proxy()` 找不到 `InvalidProxy`，錯誤訊息退回 `reqwest` 原文，且會進入一般重試。

**修正要求：**
- 錯誤訊息：代理主機無法解析時，文字含變數名（`ALL_PROXY`）與正確格式（`http://proxy.example.com:8080`），說明「no request was sent」或等效文字；不含主機與帳號密碼。
- 不重試：代理主機解析失敗視同 `InvalidProxy`（可 downcast），不進入重試路徑。
- 不改變：啟動時不結束（OQ-3，`ALL_PROXY` 不加入 `STARTUP_PROXY_VARS`）；K5b（NO_PROXY 涵蓋）、K5c（`HTTP_PROXY` 可用）、P5、P6、P6n、V 行為不變。
- 沒有協定的代理網址格式正確、可解析，但主機無法連線，不屬於 `InvalidProxy`，維持一般錯誤處理（HTTPS_PROXY 配 http 端點的情況不變）。

**驗證（必做，貼實跑輸出）：**
1. 單元測試：`ALL_PROXY` 代理主機解析失敗 → 錯誤含 `ALL_PROXY` 與正確格式、不含主機與密碼、重試次數 0；`HTTPS_PROXY` 同路徑一併補。
2. P5、P6、P6n、V、K5b、K5c 不退步。
3. `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 通過，貼 test result 行。
4. 交 qa 重跑 `tests/acceptance/D-245.sh`：K5 PASS。

**分類：** 實作缺陷
