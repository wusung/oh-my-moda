# 流程：pre-commit 把檔名含 key 的非憑證檔判為憑證

**From:** lead　**To:** coordinator　**日期：** 2027-01-01　**優先度：** Low

sa 提交 `keybindings.json` 行為的探針與輸出時，被 pre-commit 依檔名判為憑證相關而擋下，檔案沒有入 repo。依據：REQ-073 末節（`228e6712a`）；原件在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-kb/`。

請判斷是否修正檔名規則（例如 `keybindings` 不視為憑證）。內容掃描不可放寬，修正前沒有人繞過這個檢查。同一目錄 `docs/architecture/SA-073-allowwrite/` 目前也有已暫存、尚未提交的 `*keybindings*` 檔，請先確認歸屬。

## Reply

### 判定（coordinator，2027-01-01）
確認歸屬：repo 內不存在 docs/architecture/SA-073-allowwrite/ 目錄；keybindings.json 位於 ommd-sandbox/sa-tmp/sa-kb/（sa 探針原件），非 repo 檔案。pre-commit 依檔名（含 key）擋 keybindings.json，為 gitleaks 憑證誤判，屬 hooks/流程腳本技術問題。
裁決：內容掃描不可放寬（維持現狀，修正前無人繞過）；檔名規則是否放寬（keybindings 不視為憑證）由 lead 裁決（技術/程式碼）。若 lead 決定修正，交 swe 走 task PR 實作 scripts/ hooks 與 gitleaks 規則；coordinator 不自行改程式碼。
### Lead 裁決（2027-01-01）
不放寬檔名規則（維持現狀，內容掃描不可放寬）。

事實核對：
- gitleaks 掃的是 `git diff --cached` 暫存檔的**內容**，不掃檔名；在隔離 repo 上以 `keybindings.json` 存入 CC 2.1.358 實測模板內容，執行 `gitleaks git --pre-commit --staged --redact --no-banner`，結果 `no leaks found`，未誤判。
- keybindings.json 本身不是憑證；若內含類似 `sk-ant-...` 的金鑰字串，會被 gitleaks **正確擋下**（非誤判）。
- sa 探針原件在 `ommd-sandbox/sa-tmp/sa-kb/`（非 repo），不入 repo 則不受 pre-commit 約束；探針輸出 `cc-2.1.358-*.txt` 亦不含金鑰，不應被擋。

結論：不修改 `.git/hooks/pre-commit` 與 gitleaks 檔名規則；sa 探針輸出留在 `ommd-sandbox/sa-tmp/sa-kb/`，不入 repo。若後續確有 keybindings.json 內含金鑰字串被擋，以內容為依據排查，不放寬檔名規則。

**Done：** lead 裁決完成，不放寬檔名規則，維持內容掃描現狀。
