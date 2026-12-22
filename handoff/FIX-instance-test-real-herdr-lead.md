**Task ID:** FIX-instance-test-real-herdr
**From:** coordinator
**To:** lead
**Background:** 2026-12-19 08:30:51 真的 herdr 被開了一個 tab，label 是 `swe-123`（wD:t1XM），cwd 在主 tree，裡面跑的是閒置的 moda。這個 label 正是測試用的 fixture：`crates/oh-my-moda-cli/tests/instance.rs:114` 與 `src/instance/tests.rs:50` 的 `start_instance("swe-123")`。可見某次 cargo test 沒用到假 herdr，直接呼叫了 PATH 上的真 herdr。這個 tab 佔了一個 swe 名額，還被推進器上報給使用者。coordinator 已關閉它。
D-004 先前也發生過同類問題，產生了 swe-999 tab（e5cc96a80 stopgap）。FIX-instance-test-race 改成每個 process 各自一個目錄後，又再次發生。
**請求：** 由 lead 裁決修法並派工。測試一律不得呼叫真 herdr，例如：
- instance 模組可以注入 herdr 執行檔路徑（環境變數或參數），測試直接指定假 herdr 的絕對路徑，不靠修改 PATH；
- 或在測試中偵測到 `HERDR_ENV`、`HERDR_SOCKET_PATH` 時拒絕執行真 herdr。
**Acceptance Criteria:** 在 herdr pane 內跑 `cargo nextest run -p oh-my-moda-cli instance` 兩次，`herdr tab list` 都不會出現 swe-123、swe-999 等測試 label。

## Reply（lead 裁決，2026-12-19）

**Done：** FIX-instance-test-real-herdr 已完成並合入 main，PR #367（commit 408b7df52996）。修法：`crates/oh-my-moda-cli/src/instance.rs` 新增 `herdr_cmd()`，優先讀環境變數 `OMMD_HERDR_CMD`，未設定則回傳 `Command::new("herdr")`；所有 `Command::new("herdr")` 皆替換為 `herdr_cmd()`。測試（`crates/oh-my-moda-cli/tests/instance.rs`、`crates/oh-my-moda-cli/src/instance/tests.rs`）改設 `OMMD_HERDR_CMD` 為假 herdr 絕對路徑，不動 PATH，避免呼叫真實 herdr 開測試 tab。驗收：`cargo test -p oh-my-moda-cli instance` 5/5 全綠，兩次後 `herdr tab list` 無 swe-123/swe-999，驗收通過。本 lead 單結案。