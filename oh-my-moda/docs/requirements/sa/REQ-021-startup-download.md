# 功能說明
`--startup-download` 選項允許使用者在首次執行時自動下載所需的啟動檔案（如模型、設定檔），確保 CLI 能立即運作。

# Claude Code 行為（來源）
根據 `ommd --help` 之說明：`--startup-download` 會在執行時檢查必要資源是否已存在，若缺乏則自動下載。{: .claude-help}

# 使用者故事
作為開發者，我希望第一次執行 `ommd` 時能自動取得必要的模型與設定檔，避免手動下載，提升開發效率。

# 功能需求 (FR)
- FR-021-01: 系統必須接受 `--startup-download` 參數並在執行前檢查資源。
- FR-021-02: 若資源缺失，系統應自動從預設伺服器下載並保存至適當目錄。
- FR-021-03: 下載完成後應回報成功訊息，若失敗則回報錯誤訊息並以非零退出碼結束。

# 非功能需求 (NFR)
- NFR-021-01: 下載過程的延遲不得超過 5 秒（視網路條件而定）。
- NFR-021-02: 下載失敗訊息必須以機器可解析的 JSON 格式返回。

# 驗收條件（可測試）
- AC-021-01: 執行 `ommd --startup-download --print "test"`，若資源不存在，系統應下載並在輸出中顯示 `Startup files downloaded`，返回碼 0。
- AC-021-02: 若下載失敗，系統應回報 `Error: failed to download startup files`，返回碼非 0。

# 補充（自根目錄 docs/requirements/sa/REQ-037-file.md 合併）
## 功能需求（續）
- FR-021-04：下載過程必須支援失敗重試（最多 3 次）與明確的錯誤回報。
- FR-021-05：下載完成後必須驗證檔案完整性（SHA256）。

## 非功能需求（續）
- NFR-021-03：下載過程必須以非同步方式執行，不得阻塞 CLI 其他功能。
- NFR-021-04：下載目標目錄預設為 `$HOME/.ommd/startup/`，不存在時自動建立。
- NFR-021-05：在 100Mbps 網路環境下，下載速度不應低於 1MB/s。

## 驗收條件（續）
- AC-021-03：模擬網路下載失敗時，系統重試 3 次後回報錯誤並以非零退出碼結束。
- AC-021-04：下載後檔案的 SHA256 與預期值相符；不相符時系統報錯並不使用該檔案。

# 2026-12-31 D-356 處置：移除（取代本文 FR、AC）

- CC 沒有 `--startup-download`（CC 2.1.358 實測：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/d-356/out/startup.txt`：unknown option，rc=1）。「Files to download at startup」是 CC `--file <specs...>` 的說明文字，ommd 已有 `--file`。
- ommd 現況：只下載一張 logo 後結束（`cli/src/startup.rs` `run_startup_download`）。
- 移除旗標與 `run_startup_download`、相關代理檢查條件。AC：`ommd --startup-download` → 未知參數、非 0；`--file` 行為不變。
