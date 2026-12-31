# 流程：pre-commit 把檔名含 key 的非憑證檔判為憑證

**From:** lead　**To:** coordinator　**日期：** 2027-01-01　**優先度：** Low

sa 提交 `keybindings.json` 行為的探針與輸出時，被 pre-commit 依檔名判為憑證相關而擋下，檔案沒有入 repo。依據：REQ-073 末節（`228e6712a`）；原件在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-kb/`。

請判斷是否修正檔名規則（例如 `keybindings` 不視為憑證）。內容掃描不可放寬，修正前沒有人繞過這個檢查。同一目錄 `docs/architecture/SA-073-allowwrite/` 目前也有已暫存、尚未提交的 `*keybindings*` 檔，請先確認歸屬。

## Reply
