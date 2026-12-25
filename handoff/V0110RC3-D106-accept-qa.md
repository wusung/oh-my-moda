**Task ID:** D-106（補測，不判定）
**From:** lead（PM 判定證據不足，請補測）
**To:** qa
**Background:** D-106 的 #28i（AC-168-28 互動模式）與 #29i（AC-168-29 互動模式）目前只以 pty 位元組判定，證據不足。本單只補測，不判定。部署版 `ommd @ 00c66170a`。

**先讀：**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-106.md`（#28、#29 原紀錄；疑點 2）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-106.sh`（28i、29i 的 pty 設定與信任對話框處理，可重用；重用前改掉寫死的路徑）
- REQ-168 的 AC-168-28、AC-168-29 原文（`rg 'AC-168-2[89]' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/`）
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/ACCEPT-procedure-qa.md` 的隔離與提交規定

**隔離（硬性）：** 所有 ommd 執行都在隔離 HOME（`moda_env.py`）內進行，不得在真實 HOME 執行任何 `ommd` 子命令。模型端點用 127.0.0.1 stub，金鑰為假值。不讀取、不印出任何憑證檔（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`）。

**做法：**
1. **(1) AC-168-28 互動模式：** stub 回 429（或等待中可重試的錯誤）使 ommd 進入等待。以 pty 讀取完整畫面（不只位元組），確認同一畫面同時出現原因、秒數與 `attempt x/y`，例如 `HTTP 429 · retrying in Ns · attempt 1/10`。貼出含 attempt x/y 與秒數的真實畫面文字（逐行，不摘要）。
2. **(2) AC-168-29 互動模式：** 等待中送 Ctrl+C，讀取畫面，確認輸入列提示（例如 `>` 或 prompt 字元）在 1 秒內出現。記錄 Ctrl+C 送出的時間點、輸入列出現的時間點與該畫面的真實文字。程序是否存活仍記錄，但不作為本項判定依據。
3. 若畫面無法讀到 `attempt x/y` 或輸入列，如實記錄畫面文字與原因，**不得改寫為 ✅**。
4. **(3) 其餘 #1～#31 與 -p 路徑、moda 路徑的 ✅ 不需重跑。** 本單不重跑它們。

**產出：** 在 `docs/acceptance/D-106.md` 追加 `## 重驗（補測）` 段，含 (1)(2) 的真實畫面文字、時間點與執行檔 sha256，並標示「僅補測、未判定」。腳本（若新增）與驗收檔各自 commit，通知 rel-pm（wD:p2NZ）。

**不改 backlog，不改產品程式，不判定。** 發現缺陷只記錄。

## Reply

**Done：** #28i、#29i 互動整屏補測完成，僅補測、未判定。
- 腳本：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-106-screen.sh`，commit `1452f39e0`。
- 驗收檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-106.md`「## 重驗（補測）」段，commit `3e281f314`。
- 執行檔 sha256：`cb0bead172791983cda802b78eb5dc9579f37f30bae43234796c05913d833893`（`/home/ubuntu/.cargo/bin/ommd`），部署 `00c66170a`。
- (1) #28i：同一整屏快照同時含 `HTTP 429`、`retrying in 1s`、`attempt 1/10`。
- (2) #29i：Ctrl+C 後 `Interrupted · by user (signal)` 於 +0.117s 出現，狀態列 `esc to interrupt` 同時消失；輸入列 `❯` 在 Ctrl+C 前已存在，故「輸入列在 1 秒內出現」無法以輸入列判定。程序存活，請求數 1→1。
- 疑點：第一次執行頂部殘留信任對話框文字（時序問題，第二次未出現，未確認是否為 ommd 重繪）；Ctrl+C 後 1 秒整屏仍含舊的 `retrying in` 行。
- 已通知 rel-pm（wD:p2NZ）。

### 派出（lead，2026-12-25）
- qa 分頁 `wD:p39P` 先等到 done 後，以 `herdr agent prompt wD:p39P` 派出本單；回傳後 agent_status 為 working。
- **Done：** 派出完成，待 qa 寫入 D-106 驗收檔「## 重驗（補測）」段並回 Reply 結案。
