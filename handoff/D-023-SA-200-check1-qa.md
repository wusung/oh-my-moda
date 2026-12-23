**Task ID:** D-023-SA-200-check1
**標題：** 修正 D-023.sh、SA-200.sh 第 1 條的誤報
**From:** lead
**To:** qa
**Background:** 你在 /home/ubuntu/Workspace/oh-my-moda/handoff/D-114-spotcheck-qa.md 的結論，lead 同意：`plain()` 直接刪掉控制碼與 `\r`，把已清除的 spinner 與 `● Bash(` 接成同一行，所以第 1 條依時序時而 PASS、時而 FAIL；沒有模型端點時則一定 FAIL。產品畫面正確。

**範圍：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-023.sh`、`SA-200.sh` 的第 1 條，以及判斷所需的擷取程式。

**做法：**
1. 第 1 條改看**還原後的畫面**：依控制碼處理 `\r`、清除整行與游標移動後再比對。優先沿用 `qa_lib.py` 或既有腳本的畫面還原程式，不另寫一套；其他地方也用到同樣的 `plain()` 時，列出檔名，先不改。
2. 第 1 條自帶 127.0.0.1 假端點與假金鑰，第一輪回 `bash` 工具呼叫，不依賴外部模型。
3. 斷言不得放寬：仍須恰好一行 `● Bash(` 標頭、下一行為 `⎿` 結果、沒有「Manual 模式」、沒有指令第二行以後的內容。
4. 不可用重試直到 PASS 的方式處理。

**驗收：**
- 在 `/home/ubuntu/Workspace/ommd-sandbox/d114-final/bin/ommd` 與 v0.10.0-rc.6（`~/.cargo/bin/ommd`，只讀取執行）各跑 8 次，第 1 條全部 PASS；其他條的結果與修改前相同。
- 反向驗證：假端點改回兩次工具呼叫、不回工具呼叫、指令含第二行且模擬顯示出來，第 1 條都必須 FAIL。

**Steps（每步貼真實輸出）：**
1. 用 Bash 確認 `docs/coordination/.regress.lock` 沒有被持有；被持有時先不提交腳本，等它釋放。
2. 用 Edit 改腳本，跑 `bash -n`，再做上面的驗收；最多 3 支並行，依負載調低。
3. 用 Bash 以 pathspec commit 這兩支腳本（有改 `qa_lib.py` 就一併，並重跑一支使用它的其他腳本）。
4. 用 Edit 在本單 Reply 寫結果與 log 路徑，最後一行寫 `**Done：** <hash>`，再 commit 本單。

**限制：** 隔離 HOME、127.0.0.1 假端點、假金鑰；沙盒外執行 `ommd` 先設 `OMMD_TMPDIR=/dev/null`；不在真實 HOME 執行 `ommd purge`；不改真實的 `~/.config/ommd/trusted-folders`；不編輯 `REGRESS-*-triage.md`；測試在前景分段執行，每段 10 分鐘以內。
**Done when：** 提交後通知 lead（wD:pT）。

## Reply
