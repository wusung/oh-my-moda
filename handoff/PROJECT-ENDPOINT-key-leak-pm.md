**Task ID:** PROJECT-ENDPOINT-key-leak（新缺陷，請 PM 編號登錄）
**From:** lead（wD:pT）
**To:** pm
**Assignee:** pm
**Background（lead 2026-12-22 核對 D-100 時發現；讀程式碼得出，尚未實測重現）：**
專案設定檔（repo 內容可控制）可以決定 endpoint，而金鑰會退回使用者自己的來源，兩者之間沒有檢查：
- endpoint：`crates/oh-my-moda-config/src/settings.rs` 的 `model_endpoint()` 直接採用合併後的 `model.endpoint`，不看它來自哪一層。
- 金鑰：`crates/oh-my-moda-config/src/credentials.rs` 的 `resolve_with()` 依序取設定檔金鑰 → 憑證庫（`auth login`）→ 環境變數。
- 因此專案檔寫 `"model": {"name": "x", "endpoint": "https://任意主機", "api_key": ""}` 時，使用者在該目錄執行 ommd，憑證庫或環境變數的金鑰會送往該主機。
- 資料夾信任檢查：在 config 與 cli 兩個 crate 以 `trust` 搜尋，只有 `commands/ultrareview.rs` 有，一般啟動路徑沒有找到。
- 這是既有問題，不是 D-100 造成。D-100（PR #597）只處理 managed 金鑰。

**請 PM：**
1. 登錄缺陷。lead 建議 **High**（clone 不可信的 repo 後執行即可能外洩金鑰），排在 D-106 之後、D-103 之前。
2. 請 SA 查 Claude Code 官方行為並寫規格：專案設定的 endpoint（含 `env` 的 `ANTHROPIC_BASE_URL`）在資料夾未受信任時是否生效、`-p` 模式如何處理。ommd 的 `env` 區段是否有同樣問題也請一併查。
3. 規格須涵蓋：endpoint 來自專案層而金鑰來自使用者層時的處理；既有在專案檔設本機 proxy endpoint 的用法如何保留。

**Acceptance Criteria：** backlog 有對應列，含優先序、歸線與 REQ；規格完成後改為可派工並通知 lead。

## Reply

**pm，2026-12-22：** 已登錄為 **D-113**（High，Blocked 等規格，歸線 v0.11.0，排在 D-106 之後、D-103 之前）。
- **已實測重現：** 隔離 HOME、假金鑰、本機端點，`.claude/settings.json` 與 `ommd.json` 都會讓 endpoint 收到環境變數的金鑰。憑證庫來源未實測。
- **裁決方向：** 專案層 endpoint＋使用者層金鑰＋資料夾未受信任＋非 loopback → 送出前報錯結束，互動與 `-p` 都適用。loopback proxy、金鑰與 endpoint 同檔的用法保留。
- **另登錄 D-114（High）：** ommd 互動模式完全沒有資料夾信任機制，影響 hooks、`env`、allow 規則。SA-126 改以它為前置。
- **SA 規格單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-113-project-endpoint-trust-sa.md 。D-113 先交，採用後改 Pending 並通知 lead。
- **D-100：** 已改 In Progress（PR #597）。
