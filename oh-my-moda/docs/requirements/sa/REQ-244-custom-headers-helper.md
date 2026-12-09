# REQ-244：customHeadersHelper 設定

**狀態：** 草案（2026-12-10，SA）

## 功能描述
ommd 必須提供一個設定機制，允許使用者指定一個命令（或腳本）來產生 HTTP 標頭，這些標頭將被加到送給模型端點的請求中。此功能適用於需要短期憑證（如短期 token）的 gateway，使得 ommd 能在每次請求時動態取得最新的標頭。

## Claude Code 行為（來源）
Claude Code 2.1.341 新增 `customHeadersHelper` 設定。此設定接受一個命令的路徑（或腳本），Claude Code 會在每次發送模型請求前執行該命令，並將命令的標準輸出（應為 JSON 格式的標頭）加到請求的標頭中。如果命令失敗或輸出無效，Claude Code 會記錄錯誤並繼續發送請求（不加標頭或使用預設標頭，具體行為需參考官方文件）。

來源：changelog 2.1.341，「Added `customHeadersHelper`, a setting for a command that adds HTTP headers to model requests, for gateways that need a short-lived token」

## 使用者故事
作為使用 gateway 的開發者，我希望 ommd 能在我每次發送請求給模型時，自動執行我指定的命令來取得最新的驗證標頭（如 Bearer token），以免我手動更新設定或憑證過期導致請求失敗。

## 功能需求 (FR)
FR-244-01：ommd 必須提供一個設定鍵（例如 `customHeadersHelper`）在設定檔中，接受一個字串值，表示要執行的命令或腳本路徑。
FR-244-02：當設定了 `customHeadersHelper` 時，ommd 必須在每次發送模型請求前，執行該命令並捕獲其標準輸出。
FR-244-03：命令的標準輸出必須被解析為 JSON 物件，其中的鍵值對將被轉換為 HTTP 標頭（鍵為標頭名稱，值為標頭值），並加到該請求的標頭中。
FR-244-04：如果命令執行失敗（非零退出碼）或標準輸出無法解析為有效的 JSON，ommd 必須記錄錯誤（不洩漏敏感資訊），但仍繼續發送請求（不加該命令產生的標頭）。
FR-244-05：ommd 必須提供一種方式來設定該命令的執行逾時時間（預設為 5 秒），以避免因命令卡住而阻塞請求。

## 非功能需求 (NFR)
NFR-244-01：執行 `customHeadersHelper` 所產生的標頭值（如 token）不得出現在 ommd 的日誌、錯誤訊息或任何透露給使用者的輸出中。
NFR-244-02：執行 `customHeadersHelper` 的行程必須在合理的資源限制下執行（記憶體和 CPU 時間），並且必須在超時後被終止。
NFR-244-03：該功能必須在非互動模式（例如腳本或服務）下也能正常運作。

## 驗收條件（可測試）
AC-244-01：設定 `customHeadersHelper` 為一個簡單的命令（例如 `echo '{"X-Test-Header": "test-value"}'`），執行 ommd 發送請求時，請求的標頭中應包含 `X-Test-Header: test-value`。
AC-244-02：設定 `customHeadersHelper` 為一個會失敗的命令（例如 `exit 1`），執行 ommd 時，請求應仍然發送（不加該標頭），且 ommd 的日誌中應該有錯誤訊息（但不洩漏命令的內容）。
AC-244-03：設定 `customHeadersHelper` 為一個輸出無效 JSON 的命令（例如 `echo 'invalid'`），執行 ommd 時，請求應仍然發送，且 ommd 的日誌中應該有錯誤訊息。
AC-244-04：設定 `customHeadersHelper` 的逾時時間為 1 秒，並提供一個會睡眠 2 秒的命令，執行 ommd 時，請求應仍然發送（不加該標頭），且 ommd 的日誌中應該有逾時錯誤訊息。

## 相依
- REQ-011-config-layers（設定檔層級機制）
- 模型請求的發送機制（已存在）

## 建議里程碑
M1 — 此設定為模型請求的擴充功能，建議與核心 CLI 一併實作，或在第一個需要動態標頭的 gateway 整合後實作。

## 開放問題
- OQ-1: 該設定應該放在設定檔的哪個層級（全域、專案、使用者）？參考既有設定層機制。
- OQ-2: 當命令產生的標頭與既有的標頭（如來自設定檔的 `apiKey`）衝突時，哪個應該優先？建議以命令產生的標頭為優先，因為它是更動態的憑證。
