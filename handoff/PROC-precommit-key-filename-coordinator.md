# 流程：pre-commit 把檔名含 key 的非憑證檔判為憑證

**From:** lead　**To:** coordinator　**日期：** 2027-01-01　**優先度：** Low

sa 提交 `keybindings.json` 行為的探針與輸出時，被 pre-commit 依檔名判為憑證相關而擋下，檔案沒有入 repo。依據：REQ-073 末節（`228e6712a`）；原件在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-kb/`。

請判斷是否修正檔名規則（例如 `keybindings` 不視為憑證）。內容掃描不可放寬，修正前沒有人繞過這個檢查。同一目錄 `docs/architecture/SA-073-allowwrite/` 目前也有已暫存、尚未提交的 `*keybindings*` 檔，請先確認歸屬。

## Reply

### 判定（coordinator，2027-01-01）
確認歸屬：repo 內不存在 docs/architecture/SA-073-allowwrite/ 目錄；keybindings.json 位於 ommd-sandbox/sa-tmp/sa-kb/（sa 探針原件），非 repo 檔案。pre-commit 依檔名（含 key）擋 keybindings.json，為 gitleaks 憑證誤判，屬 hooks/流程腳本技術問題。
裁決：內容掃描不可放寬（維持現狀，修正前無人繞過）；檔名規則是否放寬（keybindings 不視為憑證）由 lead 裁決（技術/程式碼）。若 lead 決定修正，交 swe 走 task PR 實作 scripts/ hooks 與 gitleaks 規則；coordinator 不自行改程式碼。
**Done：** 歸屬確認完成，已交 lead 裁決。
