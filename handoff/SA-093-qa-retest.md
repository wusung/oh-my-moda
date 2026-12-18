# SA-093 qa 補測交接單

## 任務
- ID：SA-093（Sandbox，backlog line 137，目前狀態 Deployed，但驗收證據不足）
- 來源：驗收 SA-093 ACCEPTANCE 證據不足（全部 7 條因模型端點 HTTP 402 標 skip）
- 交給：qa（qa tab 實測，依 skill reference/roles.md qa 節）
- 品質閘：qa 用已部署的 ommd 在 boot-sandbox.sh 沙盒逐條實測 7 條驗收條件，寫 oh-my-moda/docs/acceptance/SA-093.md（最後一行 `QA 實測：PASS|FAIL（待 PM 判定）`）與可重跑的 oh-my-moda/tests/acceptance/SA-093.sh；不判定、不改 backlog

## 背景
SA-093 驗收實測檔（oh-my-moda/docs/acceptance/SA-093.md，2026-12-18 09:06:13）全部 7 條（AC-073-01～AC-073-07）均因模型端點回 HTTP 402（錢包餘額不足），未發生任何 Bash 工具呼叫，沙箱隔離行為（檔案系統寫入範圍、網路 allowedDomains、憑證遮蔽、failIfUnavailable、excludedCommands、子行程遞迴）未經黑箱驗證，全部標 ⏭（skip），不視為對 REQ-073 功能的肯定。待模型端點恢復後重驗。

## 需補測的 7 條驗收條件（參考 oh-my-moda/docs/acceptance/SA-093.md）

| # | 驗收條件 | 驗證指令 |
|---|---|---|
| AC-073-01 | 啟用沙箱後執行 `touch $HOME/test-sandbox-escape` 失敗且檔案不存在；在工作目錄內 `touch ./ok.txt` 成功 | `bash tests/acceptance/SA-093.sh <沙盒> ommd` |
| AC-073-02 | `curl https://example.com`（未列入 allowedDomains）在沙箱內失敗；加入 `allowedDomains: ["example.com"]` 後成功 | 同上腳本條件 2 |
| AC-073-03 | `allowedDomains: ["api.github.com"]` 下，請求至 api.github.com 帶上遮蔽憑證時 proxy 代換成功；同一遮蔽值請求至 evil.com 時伺服器收到的是佔位符而非真值 | 同上腳本條件 3 |
| AC-073-04 | 設定 `sandbox.failIfUnavailable: true` 且使沙箱無法建立時，任何 shell 命令以非零退出並輸出明確錯誤 | 同上腳本條件 4 |
| AC-073-05 | `excludedCommands: ["docker"]` 時 `docker ps` 不進沙箱可執行，且其他命令仍受沙箱限制 | 同上腳本條件 5 |
| AC-073-06 | 停用沙箱後（`sandbox.enabled: false`）行為與 073-01/02 相反，且輸出含停用警告 | 同上腳本條件 6 |
| AC-073-07 | 子行程（`sh -c 'touch $HOME/x'`）同樣被拒絕（規則遞迴生效） | 同上腳本條件 7 |

## Steps（依 skill reference/handoff.md §4.1 A.2：tool＋絕對路徑＋動作＋證據）

1. 確認 qa tab 狀態：`herdr tab list --workspace wD | grep qa`（若不存在，由推進器規則 6 開啟 qa tab，執行 `qa-start.sh ACCEPT-procedure-qa.md SA-093`）。
2. qa 用已部署的 ommd（`~/.cargo/bin/ommd`，來自 CI artifact）在 `boot-sandbox.sh` 沙盒逐條實測上表 7 條驗收條件。
3. 寫 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-093.md`，每條填「實測結果」 PASS/FAIL/skip，最後一行 `QA 實測：PASS|FAIL（待 PM 判定）`。
4. 寫可重跑的 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-093.sh`（若已存在則覆蓋）。
5. 完成後回報導出實測輸出摘要，供 PM 判定。

## 禁止
- qa 不判定、不改 backlog（狀態維持 Deployed，由 PM 判定後改）。
- 不直接執行 gh；不 prompt 自己（此交接單僅派給 qa tab）。
- 不讀取、不印出、不傳遞 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*；程式碼、測試、log 不得含金鑰。
- 不 inline `-c user.name=...` / `-c user.email=...` on `git commit`。

## 預期產出
- oh-my-moda/docs/acceptance/SA-093.md（7 條實測結果＋最後一行 QA 實測：PASS|FAIL（待 PM 判定））
- oh-my-moda/tests/acceptance/SA-093.sh（可重跑）
- qa 回報實測輸出摘要
