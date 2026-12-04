# 功能說明
`ommd update`（別名 `ommd upgrade`）檢查是否有新版本可用，有則下載並安裝；若本安裝是透過套件管理器安裝，則更新交由套件管理器處理而非自行修改二進位檔。這是客戶端自我更新路徑；伺服器端/fleet 部署（deploy-ommd.sh）不在本 REQ 範圍。

# Claude Code 行為（來源）
基於 `claude update --help`（即 `claude update|upgrade`）實際輸出：
- `claude update` / `claude upgrade`：Check for updates and install if available; package-manager installs update through the package manager.{: .claude-help}

# 使用者故事
作為以原生安裝方式使用 ommd 的開發者，我希望用一個命令檢查並套用更新，以免停留在含已知問題的舊版本；若我是用套件管理器安裝的，我希望被導引使用套件管理器而非讓 ommd 改寫自己的檔案。

# 功能需求 (FR)
- FR-072-01：系統必須實作 `ommd update` 與 `ommd upgrade`（互為別名）：查詢最新可用版本並與目前版本比較。
- FR-072-02：若有新版本且本安裝為原生安裝：下載新版本、驗證完整性（見 NFR-072-01）、原子替換現行執行檔，並輸出舊→新版本號；完成後 `ommd --version` 反映新版本。
- FR-072-03：若有新版本且本安裝經由套件管理器（如偵測到 Homebrew/npm/apt 等標記），不得自行改寫檔案；必須輸出對應套件管理器的更新指令並以非零或特定退出碼提示使用者改用該指令。
- FR-072-04：若已是最新版本，輸出明確訊息並以退出碼 0 結束，不做任何修改。
- FR-072-05：更新過程任何失敗（網路、校驗、寫入權限不足）不得留下損毀的安裝：要麼完整換成新版本，要麼完整保留舊版本。

# 非功能需求 (NFR)
- NFR-072-01：下載的二進位檔必須以發佈方簽章或固定校驗和（SHA-256 以上）驗證，驗證失敗不得安裝。
- NFR-072-02：替換程序必須原子化（先寫暫存檔、fsync、rename）；中途中斷不得造成 `ommd` 無法啟動。
- NFR-072-03：更新檢查的網路請求必須有逾時（建議 10 秒），且失敗時給出可操作的錯誤訊息；不得因更新檢查阻斷正常使用（可背景化或僅在明確呼叫時執行）。

# 驗收條件（可測試）
- AC-072-01：在模擬的發佈端（本地 HTTP fixture）提供較新版本時，執行 `ommd update`（測試環境對應 `ommd update`）後，`ommd --version` 輸出新版本號，且舊版仍可從 `.prev` 備份取得。
- AC-072-02：發佈端版本與本機相同時，`ommd update` 輸出已是最新並以 0 退出，檔案未被修改（比對 mtime/hash）。
- AC-072-03：模擬套件管理器安裝標記存在時，`ommd update` 不下載、不修改任何檔案，輸出含套件管理器更新指令。
- AC-072-04：模擬校驗和不符時，`ommd update` 以非零退出，且現行 `ommd` 仍可正常執行（未被部分覆蓋）。
- AC-072-05：斷網時 `ommd update` 於逾時後以非零退出並輸出明確錯誤，現行安裝完好。

# 相依
- 發佈管線（產生版本資訊、簽章/校驗和、下載 URL）——由平台/部署線定義；本 REQ 假設存在可查詢的「latest」端點。
- REQ-065-doctor-command（更新失敗後的診斷可由 doctor 執行）。
- 不含伺服器端部署：`scripts/deploy-ommd.sh` 與 RENAME-moda 決策不在本 REQ 範圍。

# 建議里程碑
M3 — 依賴穩定的發佈管線與版本方案；在首個正式 release 之後交付。

# 開放問題
- ommd 的發佈通道為何（GitHub Releases／自建更新端點／套件管理器）？此決定影響 FR-072-03 的偵測方式。
- 預發佈通道（stable/latest/beta）是否需要旗標，或沿用安裝時的選擇？
- 是否需要更新後自動重啟常駐程序（若未來有 daemon 模式）？
- 套件管理器安裝的偵測標記格式（如 Homebrew 的 `.metadata`、npm 的全域路徑特徵）由實作者實測後定案。
