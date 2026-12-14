# 功能描述
Jupyter 整合提供 Claude Code 與 Jupyter notebook 環境的互操作能力，使得 AI 能夠安裝 Jupyter 核心、啟動 notebook 伺服器、執行單元格程式碼及獲取即時輸出。

# Claude Code 行為（含來源）
基於 `claude --help` 顯得的 `--jupyter-kernel` 選項，Claude Code 提供 Jupyter 整合功能：
- 安裝 Jupyter 核心環境
- 啟動 notebook 伺服器
- 執行 notebook 單元格
- 獲取即時執行輸出
【來源: claude --help】{: .claude-help}

# 使用者故事
作為一個需要進行資料科學、機器學習或科學計算的開發者，我希望 Claude Code 能夠透過自然語言指令操作 Jupyter notebook，這樣我就可以專注於資料分析和模型建構，而不需要手動管理 Jupyter 環境或切換介面。

# 功能需求 (FR)
FR-104-01: 系統必須提供 `--jupyter-kernel` 選項來啟用 Jupyter 整合
FR-104-02: 系統必須能夠安裝 Jupyter 核心環境（包括必要的 Python 套件）
FR-104-03: 系統必須能夠啟動 Jupyter notebook 伺服器並指定工作目錄
FR-104-04: 系統必須能夠在指定的 notebook 中執行程式碼單元格；執行請求必須遵循標準 Jupyter Notebook 協定：透過 websocket `/api/kernels/{id}/channels` 發送 `execute_request` 訊息（含 `code` 與 `cell_index`），不得使用非標準的 REST POST `/api/kernels/{id}/execute`；`cell_index` 僅作為本地 notebook 內的單元格索引參考，不得作為協定請求體欄位。
FR-104-05: 系統必須能夠獲取並即時顯示單元格執行的輸出結果；輸出必須透過 websocket `/api/kernels/{id}/channels` 的 `execute_result`、`display_data`、`stream` 與 `error` 訊息接收。
FR-104-06: 系統必須能夠處理 Jupyter 伺服器的生命週期管理（啟動、停止、重啟）
FR-104-07: 所有 Jupyter 整合功能必須能夠透過自然語言指令被 Claude Code 的 AI 理解和操作

# 非功能需求
NFR-104-01: Jupyter 整合的回應時間應該在合理範圍內（依據操作複雜度而定）
NFR-104-02: Jupyter 整合應該適當處理錯誤情況並提供有意義的錯誤訊息
NFR-104-03: Jupyter 整合應該維護適當的安全界限（例如，限制可執行的程式碼類型）
NFR-104-04: Jupyter 整合應該支援常見的 notebook 格式（如 .ipynb）
NFR-104-05: Jupyter 伺服器應該適當處理資源耗盡和逾時情況

# 驗收條件（可測試）
AC-104-01: 給定 `--jupyter-kernel` 選項，使用系統應該能夠正確識別並啟用 Jupyter 整合模式
AC-104-02: 給定一個有效的工作目錄，使用系統應該能夠安裝 Jupyter 核心環境並啟動 notebook 伺服器
AC-104-03: 給定一個存在的 notebook 檔案和單元格索引，使用系統應該能夠執行該單元格並返回執行結果；執行請求必須經由 websocket `/api/kernels/{id}/channels` 發送 `execute_request`（含 `code` 與 `cell_index`），實測不得出現 REST POST `/api/kernels/{id}/execute`；`cell_index` 僅用於本地 notebook 索引，不得作為協定請求體欄位。
AC-104-04: 給定 Jupyter 伺服器已啟動，使用系統應該能夠透過 websocket `/api/kernels/{id}/channels` 取得單元格執行的標準輸出與錯誤輸出（`stream`、`execute_result`、`display_data`、`error` 訊息）。
AC-104-05: 給定執行中的 Jupyter 伺服器，使用系統應該能夠正確關閉伺服器並釋放資源

# 相依
- Python 環境管理（必須能夠安裝和管理 Python 套件）
- 程式執行環境（必須能夠在沙盒環境中執行程式碼）
- 檔案系統存取層（必須能夠讀取和寫入 notebook 檔案）
- 自然語言理解系統（必須能夠將使用者意圖映射到具體的 Jupyter 操作）

# 建議里程碑
M1 - 這是一個重要的整合功能，應該在實作的早期階段就完成

# 開放問題
- 應該支援哪些具體的 Jupyter 版本和相依套件？
- Jupyter 整合應該如何處理非常大的 notebook 檔案或輸出？
- 是否應該提供預設的資料科學套件環境（如 numpy、pandas、matplotlib）？
- Jupyter 伺服器的網路存取應該如何設定和限制？
- `execute_cell` 協定一致性（已釐清）：採用標準 Jupyter Notebook 協定，透過 websocket `/api/kernels/{id}/channels` 發送 `execute_request`，不得使用非標準 REST POST `/api/kernels/{id}/execute`；`cell_index` 僅作為本地 notebook 索引，不得作為協定請求體欄位。與環境中 Jupyter／mock 伺服器的協定一致性須於實作階段以 mock 伺服器驗證（針對 SA-208 PR #81 review agent FAIL 的「需求待釐清」項目）。