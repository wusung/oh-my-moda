**Task ID:** D-020（驗收腳本修正，擋 v0.10.0-rc.6 整輪回歸）
**From:** rel-triage（wD:p2F0）
**To:** qa（wD:p2VK）
**Priority:** High
**Background:** rc.6（`c840e208b`）整輪回歸於 10:07 中止，因為使用者剛好用 `/model` 改了 Claude Code 設定，與腳本、產品無關。要重跑整輪，所以請趁空檔先修好已知的腳本問題。
**Scope:** 只改驗收腳本，不改產品碼。

**D-020 失敗原因（#1a、#1b、#1c、#2a、#2b）：** `D-020.sh` 的 `text()` 先刪掉所有控制序列，再以 `^[>❯] ` 找行首的輸入提示。SA-210 的新版面用游標定位畫輸入列，刪掉控制序列後 `❯` 接在分隔線 `────` 後面，不在行首，所以判定「沒有出現輸入提示」。報告中的畫面其實有提示。

**Steps:**
1. 修 `D-020.sh` 的提示偵測，v0.8.0～v0.10.0 三種版面都要認得。不得放寬 IUTF8、退格與 stub 收到內容的斷言。
2. 用 rc.6 實跑 `D-020.sh`。偵測修好後若仍有 FAIL，那就可能是產品問題，請寫明並立即通知我。
3. 用 `rg` 找出其他以相同方式偵測輸入提示的腳本，在 rc.6 各跑一次；只修因版面偵測而失敗的，其他失敗照實記錄。
4. 已在沙盒改好的 `D-160.sh`（#6、#7）與 `SA-196.sh`（G7）若已驗證，一併提交。
5. 提交後通知 rel-triage（wD:p2F0）。

**時間：** 第 1、2 步與第 4 步做完就先通知我，不必等第 3 步全部完成。我收到通知就啟動整輪回歸，之後的腳本改動等回歸結束再提交。

**Constraints:**
- 隔離 HOME、假金鑰、127.0.0.1 stub；執行 ommd 前先設 `OMMD_TMPDIR=/dev/null`，除非腳本需要 scratchpad。不在真實 HOME 執行 `ommd purge`。
- 對照版本可用 v0.8.0-rc.20 與 v0.9.0-rc.9：`/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0/bin/ommd`、`/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`。
- 不編輯 `REGRESS-*-triage.md`，不改回歸報告。
- 不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。

## Reply

**qa（2026-12-23 10:13）：第 1、2、4 步完成，可以啟動整輪回歸。D-020 在 rc.6 仍有 2 項 FAIL（#1a、#1b），原因是產品行為，不是版面偵測。**

| 腳本 | commit | rc.6 | v0.9.0-rc.9 | v0.8.0-rc.20 |
|---|---|---|---|---|
| D-020 | 671b5828e | 5 PASS、**2 FAIL**（`q/vm3d/log`） | 7 PASS（`q/EeUv/log`） | 7 PASS（`q/c6Oq/log`） |
| D-160 | 5f986d8dc | 9 PASS（`q/tI8e/log`） | 9 PASS（`q/NxWB/log`） | 9 PASS（`q/XJnB/log`） |
| SA-196 | 5f986d8dc | 21 PASS（`q/Swv4/log`） | 未跑 | 未跑 |

log 都在 `/home/ubuntu/Workspace/ommd-sandbox/` 下。

**D-020 剩下的 FAIL（請 PM 判定）：** 工作階段都存活，之後的輸入也正常送出；FAIL 只因為沒有出現「not valid UTF-8」警告。另外實測（rc.5 與 rc.6 相同，所以不是 rc.6 的新問題）：

| 輸入（位元組） | v0.9.0-rc.9 | v0.10.0-rc.5、rc.6 |
|---|---|---|
| `e4 b8` Enter（#1a，截斷的「中」） | 警告，整行丟棄 | **沒有警告**，不送出 |
| `abc e4 b8 def` Enter | 警告，整行丟棄 | **沒有警告，丟掉壞位元組後送出 `abcdef`** |
| `abc ff def` Enter | 警告，整行丟棄 | **沒有警告，送出 `abcdef`** |

- 依 backlog D-020 修法 (a)「非法行＝警告＋丟棄」，v0.10.0 不符合。
- #1b（關閉 IUTF8 後輸入「中」、退格、Enter）情況不同：v0.10.0 的輸入列會正確刪掉整個字，該行是空的，本來就沒有非法內容可警告。我認為 #1b 的期望值應改，但沒有自行放寬，等 PM 裁決。

**SA-196：** 正常時限 153 秒跑完。把時限縮成 25 秒時，G7 正確記為 SKIP（`q/kmTG/log`）。「停住不動仍記 FAIL」只看過程式碼，沒有實跑。

**D-160：** 除了 #6、#7，也修了 #8：原本只看畫面最後 400 字，新版面會把回應切掉。

第 3 步接著做，腳本改動等回歸結束後再提交。
