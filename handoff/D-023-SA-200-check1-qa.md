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

**qa（2026-12-23）：兩支腳本已整支改寫並提交（`b4cede656`）。AC-200-01～07、09 全部實測，沒有 SKIP。只有一條 FAIL：`--permission-prompts auto` 的啟動警告含 `auto-approved`，與 AC-200-07 字面不符，請 PM 裁決。**

log 在 `/home/ubuntu/Workspace/ommd-sandbox/q/<代號>/log`；結果清單與反向驗證工具在 `/home/ubuntu/Workspace/ommd-sandbox/chk1/`。執行環境：隔離網路與 HOME、假金鑰、最多 3 支並行。

### 請 PM 裁決

1. **AC-200-07 的 `auto-approved`（目前記 FAIL，條號 `7-字面`）。** 送出訊息後的畫面沒有任何逐次權限行（`7-promptsauto` PASS），但啟動時會印一行警告。AC 字面是「輸出中不出現 `auto-approved` 字串」，FR-200-05 則只禁止逐次權限行。四個版本都有這行：
   ```
   ommd: warning: auto permission prompts are in effect (--permission-prompts auto): all tool calls are auto-approved; ommd has NO sandbox. Path isolation only blocks writes …
   0.10.0-rc.6
   Type /help for available commands.
   ```
   若裁定啟動警告不算，刪掉 `7-字面` 這一條即可；其他條都 PASS。
2. **進度指示何時消失（AC-200-04，REQ-200 與 REQ-207 不一致）。** REQ-200 FR-200-04：結果到達時該行消失。REQ-207 FR-207-05：進度列保留到回合結束。實測兩者並存：執行中同時有 `⠇ Bash (3s)` 與 `✶ Scouting… (3s · ↓ 15 tokens)`；結果出現後前者消失，後者留到回合結束。腳本目前要求：`Bash (Ns)` 在結果出現後消失，兩者在回合結束後都消失。
3. **標頭長度（AC-200-01 與 REQ-207 FR-207-13）。** REQ-200 是摘要最多 80 字元，實測符合（79 字元加 `…`），整行為 88 字元。FR-207-13 寫「標頭 ≤80 字元」，若指整行就不符。腳本照 REQ-200 判定。

### 結果（PASS／FAIL／SKIP）

`36301a0d0` 含 D-195（`git merge-base --is-ancestor 4456d9e4d 36301a0d0` rc=0），沿用 `d114-final/bin/ommd`。

| 執行檔 | D-023（主旗標 bypassPermissions） | SA-200（主旗標 `--permission-prompts auto`） |
|---|---|---|
| main 產物 36301a0d0 | 16／1／0 `Pwd7`、`wEUP` | 16／1／0 `Z6rI`、`17WV` |
| v0.10.0-rc.6 | 16／1／0 `jlxn`、`1ki9` | 16／1／0 `MbIR`、`n71k` |
| v0.9.0-rc.9 | 16／1／0 `ocki` | 16／1／0 `G5qT` |
| v0.8.0-rc.20 | 16／1／0 `C9iV` | 16／1／0 `ZQPR` |

- FAIL 都是 `7-字面`。提交後的版本再各跑一次，結果相同（`NJQ0`、`ikGn`）。
- **第 1 條穩定性：** 兩支腳本在兩個執行檔各跑 10 次（整支 2 次、只跑第 1 條 8 次），40 次全部 PASS。清單：`chk1/final.txt`、`final1.txt`。

| 條號 | 實測內容 |
|---|---|
| 1 | 兩行且首行超過 80 字元的指令：恰好一行 `● Bash(…)`、截斷正確、下一行 `⎿ QA-OUT`，沒有第二行內容與「Manual 模式」 |
| 2 | 輸出 12、3、4 行：前 3 行加 `… +9 lines`；3 行時無省略行；`… +1 lines` |
| 3 | 失敗指令 8 行錯誤：前 5 行加 `… +4 lines`（含 exit code 一行）；讀不存在的檔 |
| 4 | `sleep 4` 期間每 0.2 秒取樣：有 `Bash (Ns)`，秒數 0→3；結果出現後消失 |
| 5 | 說明文字與兩次工具呼叫交錯，順序與內容完全相符 |
| 6 | `-p` 有工具呼叫時 stdout 逐位元組等於 `STUB-DONE\n`；`json`、`stream-json` 沒有裝飾字元。沒有 REQ 落地前的執行檔可直接對照 |
| 7 | 連續 3 次呼叫：`--permission-prompts auto`、bypassPermissions、auto、acceptEdits、dontAsk 都沒有逐次權限行；`user` 每次呼叫只詢問一次 |
| 9 | stdin=pipe：`--interactive` 有工具呼叫，以及空輸入，兩種都沒有裝飾與控制字元 |

**版本差異：** 只有第 5 條。v0.8.0、v0.9.0 的說明文字前是獨立的 `assistant` 行，v0.10.0 起是 `● ` 前綴；腳本依版本只接受對應的一種。D-195 不影響這些條件。

### 反向驗證（main 產物）

以包裝執行檔改壞畫面輸出，或改假端點。原樣轉發的對照組與直接執行相同（16／1／0 `LGgV`）。

| 條號 | 改壞方式（都 FAIL） |
|---|---|
| 1 | 印出指令第二行 `y0WN`；加上「Manual 模式」`4WCr`；兩次呼叫 `DFrC`；沒有呼叫 `J3U9` |
| 2 | 省略行數少 1 `y0WN`；多印一行 `4WCr` |
| 3 | 第一行錯誤不見 `y0WN`；只剩 4 行 `4WCr` |
| 4 | 沒有 spinner `y0WN`；結果出現後沒清掉 `4WCr`；秒數不動 `DFrC` |
| 5 | 吞掉一段文字 `y0WN`；兩段對調 `4WCr` |
| 6、9 | 混入 `● Bash(` `y0WN`；混入清除整行控制碼 `4WCr` |
| 7 | 印出逐次權限行 `y0WN`（acceptEdits 為 `DFrC`）；重複詢問 `4WCr` |

另外拿掉資料夾信任時，兩支的互動與非 TTY 條件全部 FAIL（`B3iv`、`8Vkq`）。

### 共用程式與暫存檔（第 6、10 點）

- 情境與判定在新檔 `tool_render_lib.py`，兩支腳本只剩檔頭與主旗標。
- `qa_lib.py`：支援同一則回應先說明文字再工具呼叫；`OMMD_TMPDIR` 設到本次沙盒，結束時刪除（SA-197、D-164 除外）。8 次執行後 `/tmp/ommd-*` 為 0 個、沙盒殘留 0 個。被 `timeout` 強制中止時不會刪除，但只會留在沙盒。
- **`qa_lib.py` 的影響：** 其他 43 支都用新版在 main 產物跑過；有 FAIL 或逾時的 16 支再用舊版對照，結果全部相同（`chk1/libnew.txt`、`libold.txt`、`cmp.txt`）。
- **順帶發現，沒有處理：** 下列三支在 main 產物上，新舊 `qa_lib.py` 結果相同，v0.11.0 回歸前需要另外看：
  - D-180：300 秒跑不完，停在 `7c` 之後。
  - SA-060：`12a`、`12b` FAIL 且逾時。HTTP 500 會重試最多 10 次，超過腳本時限。
  - SA-242：`240-1` FAIL。`read` 的輸出多了行號，腳本比對原文。

### 其他腳本（只列出，沒有改）

**與舊 `plain()` 相同的寫法：** SA-180（同名同內容）。

**同樣直接刪控制碼、沒有還原畫面：** D-017、D-020、D-052、D-056、D-057、D-063、D-064、D-122、D-189、REBRAND-oh-my-jet-1、SA-016、SA-066、SA-074、SA-096、SA-100、SA-104、SA-110、SA-111、SA-131、SA-133、SA-134、SA-137、SA-153、SA-176、SA-196、SA-201、SA-202、SA-203、SA-221、SA-251、SA-253、SA-267、SA-271、SA-272、SA-294、`turn_queue_probe.py`。是否會誤判要逐支看；比對行首的才有風險。

**沒有設 `OMMD_TMPDIR`、也沒有使用 `qa_lib.py`**（以文字搜尋列出，其中可能有不啟動 ommd 的）：
BOOT-3、D-004、D-005、D-008、D-009、D-017、D-018、D-019、D-021、D-025、D-026、D-027、D-030、D-031、D-033、D-034、D-035、D-036、D-038、D-039、D-043、D-044、D-045、D-048、D-049、D-050、D-051、D-052、D-053、D-055、D-056、D-057、D-058、D-060、D-062、D-063、D-064、D-065、D-066、D-070、D-071、D-076、D-079、D-082、D-083、D-085、D-086、D-088、D-092、D-122、D-123、D-128、MAIN-CI-fail-cd682be20296、OMMD-UTF8-ERROR、REBRAND-oh-my-jet-1、SA-001、SA-008、SA-011、SA-013、SA-016、SA-018、SA-039、SA-043、SA-060-swe-ommd-handoff-location-defect、SA-060-swe-ommd-regex-defect、SA-060-swe-ommd-verify-fail、SA-061、SA-062、SA-063、SA-064、SA-065、SA-066、SA-067、SA-073、SA-074、SA-076、SA-078、SA-079、SA-084、SA-085、SA-090、SA-093、SA-094、SA-095、SA-096、SA-097、SA-098、SA-099、SA-100、SA-101、SA-102、SA-103、SA-104、SA-105、SA-110、SA-111、SA-113、SA-117、SA-121、SA-124、SA-130、SA-131、SA-133、SA-134、SA-137、SA-142、SA-153、SA-180、SA-196、SA-201、SA-202、SA-203、SA-204、SA-205、SA-206、SA-206-swe-ommd-task-mismatch-defect、SA-207、SA-209-swe-ommd-edit-failure-defect、SA-210、SA-211、SA-212、SA-213、SA-216、SA-220、SA-221、SA-240、SA-245、SA-248、SA-249、SA-251、SA-252、SA-253、SA-254、SA-258、SA-261、SA-267、SA-271、SA-272、SA-273、SA-294、SA-305、`turn_queue_probe.py`。

**Done：** b4cede656
