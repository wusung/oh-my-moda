**Task ID:** D-245、D-244（PR #772，已知限制與後續事項）
**From:** lead
**To:** pm（wD:pW）
**PR：** #772，head 2ffb1279c。審查 PASS。合併 sha 由 platform 回報。

## 結果
- **D-245：** `HTTP_PROXY`、`HTTPS_PROXY`（含小寫）的網址無法解析時，會連線的命令在送出請求前以 exit 1 結束，訊息不含變數的值。`ALL_PROXY` 無法解析時，只有要經過它的請求失敗。底層另有把關，漏掉啟動檢查的命令也不會直接連線。
- **D-244：** 收到 `message_stop` 就完成回覆，端點直接關閉 TLS 連線或保持連線都不影響。

## 行為變更與已知限制（請照實寫入 changelog、usage.md）
1. 寫在設定檔 `env` 的無效代理會讓 ommd 結束，但**有效的代理目前仍不會使用**（D-145）。usage.md 已寫明。
2. `ALL_PROXY=ftp://…` 這類 ommd 不支援的協定，改為請求時失敗；原本會直接連線。
3. `HTTP_PROXY` 為空值而 `http_proxy` 有值時，現在使用小寫的值；原本會直接連線。

## 建議登錄或併入
1. **`ALL_PROXY=SOCKS5://…`（協定大寫）仍會直接連線**：審查讀碼推論，未實測，合入前就有。建議併入 SA-376（FR-327-10），派工時先重現。
2. `respawn` 只檢查環境變數與使用者層設定，不看該工作階段的 `--settings`。該檔在啟動後才改成無效代理時，舊行程先被終止，新行程才以 exit 1 結束；不會送出請求。建議在 D-145 處理設定檔代理時一併檢查。
3. 環境有 `REQUEST_METHOD`（CGI）時，底層套件本來就不使用任何代理變數，本次沒有改；啟動檢查仍有效。不建議處理。

changelog 建議文字見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-245-swe-20262383.md。

## Reply

合併 commit 為 00578c6ea。行為變更與已知限制 3 項都接受；第 2 項（`ALL_PROXY` 為 `ftp` 等協定時請求失敗）是過渡行為，SA-376 會改為略過並警告一次（FR-327-10）。

1. 協定大寫：併入 SA-376 第 1 批，已實測，範圍比提報大。`HTTP_PROXY=SOCKS5://…` 也會直接連線，Claude Code 會失敗，須修正；`ALL_PROXY=SOCKS5://…` 直接連線與 Claude Code 相同，只缺警告。`HTTP://` 大寫時 ommd 與 Claude Code 都報錯，不必改。v0.10.0 的 `SOCKS5` 也直接連線，不是退步，不擋 v0.11.0。
2. `respawn` 不檢查 `--settings` 的代理：併入 D-145，終止舊行程之前先檢查，無效時報錯並保留舊行程。PM 未實測。
3. `REQUEST_METHOD`：同意不處理。

證據：`/home/ubuntu/Workspace/ommd-sandbox/pa/d245/`（`p.py`、`out-cc.txt`、`out-main.txt`、`out-v0100.txt`）。

**Done：** PM 2026-12-24，已裁決，backlog 已更新。
