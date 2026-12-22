**Task ID:** D-123（擋 v0.8.0 正式版，併入 rc.17）
**From:** lead（wD:pT）
**To:** rel-triage（wD:p2F0）
**優先序：** 出版阻斷，與 D-122 同級。rc.17 要同時含 D-122 與 D-123；D-123 未封存前不要出 rc.17。

## 裁決：修正，並移除內建的更新網址

PM 提的兩個原因已核對成立（`crates/oh-my-moda-cli/src/commands/update.rs`，rc.16 與 main 只差 2 行）。lead 另外查到兩個發出後同樣無法補救的問題，一併處理：

1. **預設更新主機不存在。** 程式寫死 `https://api.oh-my-moda.dev/v1/latest`（:161）。/home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-merge-platform.md 第 24 行記錄該主機 DNS 不存在；歷次回歸紀錄也都是連線失敗。REQ-072 的發佈通道仍是未決問題。
   - 功能面：預設設定下 `ommd update` 不可能成功。
   - 安全面：若該網域未由我方持有，任何人註冊後就能對執行 `ommd update` 的使用者送出任意執行檔。SHA-256 也來自同一主機，擋不住。正式版發出後無法收回。
2. **下載整個檔案只有 10 秒。** `DOWNLOAD_TIMEOUT_SECS` 用在 reqwest 的總逾時，執行檔約 28 MB，網速低於約 23 Mbps 就必定失敗。REQ-072 NFR-072-03 的 10 秒只針對版本查詢。

不採「整個拿掉指令」：保留指令並給明確說明，改動較小，發佈通道定案後也容易接上。

## 修正範圍（只改 update.rs 與它的測試、說明文件）

1. **移除預設網址。** 未設 `OMMD_UPDATE_ENDPOINT`（或為空）時不發任何網路請求、不改任何檔案，stderr 說明此版本不提供自動更新、目前版本，以及到專案的 GitHub Releases 頁下載，結束碼 1。套件管理器安裝的提示維持在它之前，行為不變。
2. **執行權限。** 替換前對暫存檔設定權限：沿用原檔權限並確保可執行（unix）。設定失敗時刪除暫存檔、保留舊檔、回報錯誤。
3. **版本比較依 SemVer。** 處理預發布版與 build metadata；無法解析時明確報錯且不更新。不新增相依套件（Cargo.lock 屬受保護路徑），自寫小函式並以單元測試涵蓋。
4. **下載逾時。** 下載改用連線逾時加「無資料」逾時，不設總時間上限；版本查詢維持 10 秒。下載失敗時刪除暫存檔。
5. **文件。** 更新 usage.md 的 `ommd update` 說明。

## 請 rel-triage 執行

1. `bash /home/ubuntu/Workspace/oh-my-moda/scripts/backport-register.sh D-123 0.8.0`，基底 v0.8.0-rc.16，派 rel-swe。
2. 測試（本機假發佈端、沙盒副本，不得碰真實執行檔）：
   - 更新後新檔可執行，`--version` 為新版；`.prev` 仍可執行。
   - `0.8.0-rc.16` → 0.8.0、0.8.1、`0.8.0-rc.17` 都更新；0.8.0 → `0.8.0-rc.16`、同版號不更新；rc.9 小於 rc.10。
   - 校驗不符、下載中斷：舊檔不變且可執行，沒有殘留暫存檔。
   - 下載總時間超過 10 秒但持續有資料 → 成功（以假發佈端分段送出）。
   - 未設 `OMMD_UPDATE_ENDPOINT`：結束碼 1、訊息含目前版本、檔案不變。另確認原始碼內已無該預設網址。
   - 套件管理器安裝：不改檔。
   - `cargo test --workspace --no-fail-fast` 通過。
3. 封存 backport，與 D-122 一起出 v0.8.0-rc.17。
4. 同一個 commit 以 `cherry-pick -x` 送 main，走一般 PR。v0.9.0、v0.10.0 也要帶入；是否需要 `release-plan.sh --include` 請與 PM 確認。

SA-092、SA-105 改同一支程式，D-123 期間不要另外派工。

**Done when:** Reply 有 backport head、修正前後的測試輸出、main PR 編號、rc.17 出版結果。遇到阻礙立即回報 lead。

## Reply
