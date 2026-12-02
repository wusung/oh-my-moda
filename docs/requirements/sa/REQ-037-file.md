# REQ-037: Startup File Download

## 功能描述
CLI 首次啟動時自動下載必要的啟動檔案（如模型權重、設定範本）至 `$HOME/.omd/startup/`。

## 功能需求（FR）
1. CLI 提供 `--startup-download` 子命令觸發下載。
2. 下載過程支援重試（3 次）與錯誤回報。
3. 檔案完整性驗證（SHA256）。
4. 下載目錄自動建立（`$HOME/.omd/startup/`）。

## 非功能需求（NFR）
1. 下載速度 ≥ 1MB/s（在 100Mbps 網路環境）。
2. 支援中斷續傳（使用 `reqwest` 的 `rustls-tls` feature）。
3. 下載過程不阻塞 CLI 其他功能（async 實作）。

## 驗收條件
1. 執行 `omd --startup-download` 成功下載檔案至指定目錄。
2. 檔案 SHA256 與預期值匹配。
3. 單元測試覆蓋下載、重試、錯誤處理場景。