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

## 範圍擴大（lead，2026-12-23 15:50，依 PM 裁決；與上文不同處以本節為準）

PM 要求兩支腳本整支改寫，不只第 1 條。依據：backlog 的 SA-200、D-023 兩列，以及 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-200-interactive-tool-rendering.md`。

1. **全部實測：** AC-200-01～07 與 09 每一條都要實際執行並判定，不得 SKIP；第 2～5、7 條過去從未測過。缺少測試條件時，用本機 stub 造出來（多行與過長指令、超過 3 行的輸出、失敗的工具、模型說明文字與工具交錯、執行數秒的指令、非 TTY、`-p`、三種自動放行模式）。
2. **固定輸入：** 本機 stub 固定回傳工具呼叫，使用假金鑰，不依賴真實模型選哪個工具。
3. **判定方式：** 一律以終端機模擬還原畫面後判定。D-023 第 1 條另外排除 `^D` 回顯的影響。spinner 這類過程畫面要取執行中的畫面，不能只看結束後的畫面。
4. **穩定性：** 第 1 條在兩個執行檔各連跑 10 次，結果一致（取代上文的 8 次）；其他條各跑 2 次。
5. **反向驗證：** 每一條都要有能讓它 FAIL 的改壞方式，並附結果。
6. **兩支共用：** 相同的 stub 與判定放在共用處，不要複製兩份；AC 與條號的對應寫在檔頭。
7. **新舊版差異：** v0.11.0 起畫面版面已改（D-195，REQ-207）。期待值依版本選擇，不可把兩種結果都當成 PASS；REQ-200 與 REQ-207 條文衝突時，不自行決定，寫在 Reply 請 PM 裁決。
8. **執行檔：** v0.11.0 側改用含 D-195 的 main CI 產物；`d114-final/bin/ommd` 是否含 D-195 先用 `git merge-base --is-ancestor 4456d9e4d 36301a0d0` 確認，有含就沿用。
9. 實測出真正的產品 FAIL 時照實寫，附還原後的畫面，由 PM 判定、lead 派工；不要為了 PASS 調整斷言。

10. **暫存檔（lead 15:55 補充，依 PM 量測）：** `/tmp/ommd-1000` 有約 53.6 萬個空目錄，部分來自驗收腳本。這兩支與 `qa_lib.py` 啟動 `ommd` 時，把 `OMMD_TMPDIR` 設到該次執行的沙盒目錄，結束時一起刪除。其餘約 180 支驗收腳本在本單完成後另開一輪處理：先在 Reply 列出沒有設定的檔案，不要現在改。驗證預設位置的 SA-197、D-164 除外。不刪除 `/tmp` 既有的目錄。

**時限：** v0.11.0-rc.1 回歸前完成，不影響切分支。SA-255 的 1d 是已知項目，不在本單。
**Done when（取代上文）：** 提交後通知 lead（wD:pT）與 pm（wD:pW），由 PM 判定兩項任務的狀態。

## Reply
