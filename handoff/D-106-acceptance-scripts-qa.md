**Task ID:** D-106（驗收腳本準備）
**From:** lead（wD:pT）
**To:** qa
**Assignee:** qa
**期限：** 含 D-106（PR #600）的 rc 部署之前。
**Background：** D-106 讓模型請求預設重試最多 10 次（429、5xx、連線錯誤），連不上或持續錯誤時約 160～200 秒才失敗。部分驗收腳本以舊的重試行為斷言，部署後會誤判或逾時。以下由 swe 讀腳本得出，未實跑；規格為 REQ-168 B 節（FR-168-16～25）。

**Lead 裁決：**
1. `D-048.sh` 5b／5c（持續 overloaded，斷言 3 個請求）：設 `CLAUDE_CODE_MAX_RETRIES=2`。新版是 1 次加 2 次重試共 3 個請求；舊版不認這個變數，預設也是 3 個。斷言不變，新舊版都適用。
2. `D-021.sh`、`SA-110.sh`、`SA-133.sh`（1b）、`SA-180.sh`（AC-180-04）以及其他由 stub 回 429／5xx、或故意連不上的腳本：目的不是測重試的，加 `CLAUDE_CODE_MAX_RETRIES=1`。
   - 設 1 仍會重試 1 次，共 2 個請求。斷言請求數的腳本要逐一確認，不可只加變數。
   - `D-021.sh` 測 fallback 切換。有下一個模型時同一模型最多重試 2 次（FR-168-24），請確認設 1 之後的切換時機，並更正註解。
3. 腳本若會清掉 `CLAUDE_*` 環境變數，要在清除之後才設。

**Steps（每步貼真實輸出）：**
1. Read 上列規格（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/ 下的 REQ-168）與 /home/ubuntu/Workspace/oh-my-moda/handoff/D-106-swe-20262205.md 的 Reply。
2. 用 rg 在 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/ 找出全部 stub 回 429／5xx 或連不上端點的腳本，逐一 Read 相關段落，列出是否受影響。
3. 用 Edit 改寫受影響的腳本。
4. 在沙盒以目前部署版重跑每支改過的腳本，附改寫前後結果。需要真實模型額度的情境照實註明，不要略過不提。
5. 以明確 pathspec commit（訊息以 `D-106: ` 開頭，不用 -c user.name／email），貼 `git log -1 --stat`。
6. 用 Edit 在本單 Reply 寫清單、結果，以及新版部署後要再重跑的腳本。

**Acceptance Criteria：** 受影響腳本全部列出並處理；沒有放寬斷言；在目前部署版的結果不比改寫前差。

**限制：** 不改產品程式碼、不改 backlog、不判定驗收。執行 ommd 一律在沙盒內並直接包 timeout：`timeout 60 ommd … </dev/null 2>&1 | head -200`。不印出環境變數的值；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。

## Reply
