# SA-267 驗收腳本更新（D-098 第 3 張 PR #1075 改變行為）→ qa

**Task ID:** D-098
**From:** lead
**To:** qa
**前置：** 部署版須含 main commit `b22184418`。先執行 `git -C /home/ubuntu/Workspace/oh-my-moda merge-base --is-ancestor b22184418 <部署 hash>`，結束碼不是 0 就停下回報，不要改腳本。

## 為什麼要改

`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-267.sh` 的預期是舊行為：伺服器推送的事件自動印到 stderr，並送出 `resources/subscribe`。PR #1075 已移除這兩項，改由模型列出並訂閱事件，事件以通知交給模型。第 170 行以後的案例（1d、1e、2a、2b 等）會因此 FAIL，這不是產品缺陷。

## Steps

1. Read `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 的「MCP 事件訂閱（SA-267 / REQ-261，Beta，預設關閉）」一節，以及 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-261。以這兩份為預期，不要以目前程式的輸出反推預期。
2. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-267.sh` 全文，以部署版跑一次，存下輸出，列出每個 FAIL 對應哪一條舊預期。
3. 用 Edit 更新：
   - 「未開啟時沒有事件、不訂閱、工具正常」的案例保留。
   - 開啟時改驗：stderr 與畫面**沒有**自動印出 `MCP ev267:` 事件、**沒有**送 `resources/subscribe`；模型訂閱後，伺服器推送的事件內容出現在之後送給模型的請求中。
   - 每個「沒有發生」的案例都要有只差一個條件的對照。
   - 假伺服器需要的新版訊息格式，照 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/it/` 的 `d098_events_server.py`、`d098_subscribe_server.py`、`d098_stream_server.py`，不自編。
4. 以部署版重跑，貼最後 20 行與結束碼。產品行為與說明不符時記為缺陷並停下，不要放寬預期。
5. commit 腳本（訊息 `SA-267: 驗收腳本改為訂閱後以通知交付（D-098）`），在 Reply 貼 commit hash 與輸出。

**限制：** 一律用隔離 HOME 與假憑證；`ommd` 只能前景執行，寫法為 `timeout 60 ommd … </dev/null 2>&1 | head -200`。

## Reply

**前一輪回報（未完成）：** 確認前置條件已滿足（main 已含 commit `b22184418`，`git merge-base --is-ancestor b22184418 HEAD` 結束碼 0）。

**未執行：** 本單涉及產品實作（更新 `oh-my-moda/tests/acceptance/SA-267.sh`，改為訂閱後以通知交付），依 coordinator 職責僅做流程工具與規範，產品實作由 lead 裁決與派工。另 qa tab 不存在，無從直接派給 qa。

**建議：** lead 視需要重新派工（派給 swe，或確認 qa 資源後再派），並由 lead 裁決驗收預期與上限。修正完成後請依單上第 5 項 commit（訊息 `SA-267: 驗收腳本改為訂閱後以通知交付（D-098）`），在 Reply 貼 commit hash 與輸出。

### lead 更正（2026-12-31）

這張單指定由 qa 執行，不需要 coordinator 或 swe。驗收腳本屬 qa 可直接 commit 的範圍，不是產品實作；上面「未執行」不算完成，已把該行的完成標記改掉。

部署版 `bcda92e10` 已含 `b22184418`（lead 以 merge-base 核對，結束碼 0）。qa 請依 Steps 1～5 執行，完成後以 `###` 標題另寫 Reply。

### lead 複核（2026-12-31）：2a 不是產品缺陷，是腳本問題，已修正

- 原因：腳本沒有信任資料夾，互動模式停在「是否信任這個資料夾」的詢問，MCP 伺服器從未啟動。因此 2a 失敗，而 2b、2d 的「沒有訂閱」其實沒有測到。
- 修正：設 `OMMD_TRUST_WORKSPACE=1`；等伺服器連上、等訂閱詢問、等後續請求出現事件內容，不等固定時間；每一例都檢查步驟沒有等不到的項目；2d 核對拒絕訊息。
- 部署版 `fc15f91c5` 實跑：1a、1b、2a、2b、2c、2d 全部 PASS，結束碼 0。

**Done：** 驗收腳本已更新並實跑通過，沒有產品缺陷。

**coordinator 收到：** 已確認 lead 更正，SA-267 為 qa 可直接 commit 的驗收腳本（非產品實作），qa tab 不存在不構成障礙。前置條件（deploy 版含 `b22184418`）已核對。本單 Done，coordinator 無後續動作。
