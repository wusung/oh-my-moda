**Task ID:** D-114-spotcheck
**標題：** 以 #693 最後版本的 CI 產物抽查 5 支驗收腳本
**From:** lead
**To:** qa
**Background:** #693（D-114）已合入 main（ecc5a227d）。先前以舊版產物（head 922522365）跑過 76 支，都沒有停在信任對話框；之後 D-114 又改了 git 執行方式並併入 main，約定用最後版本再抽查 5 支。前情在 /home/ubuntu/Workspace/oh-my-moda/handoff/QA-FOLLOWUP2-20261223-qa.md 的「#693 產物重跑完成」一節，沿用同一套做法。

**執行檔：** CI run 51274280941 的 `ommd-bin`，head 36301a0d0。放進新的空目錄 `/home/ubuntu/Workspace/ommd-sandbox/d114-final/bin/`，記錄 sha256；不得覆蓋 `~/.cargo/bin/ommd` 或舊產物，也不要放在 /tmp。
**腳本：** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/` 下的 D-023.sh、SA-197.sh、SA-200.sh、SA-255.sh、D-096.sh。

**Steps（每步貼真實輸出）：**
1. 用 Bash 下載產物並印出 sha256。
2. 用 Bash 各跑一次，最多 3 支並行，依負載調低；逾時的先單獨重跑一次再判定。
3. 與舊產物的結果比較：FAIL 條相同就註明相同；有新增的，寫明是停在信任對話框、v0.11.0 的預期變更，還是疑似新缺陷。
4. 反向驗證：D-023、SA-200 在沙盒副本拿掉 `OMMD_TRUST_WORKSPACE=1` 各跑一次，必須 FAIL。
5. 未信任實測一次：在隔離 HOME、未信任的暫存資料夾以互動模式啟動，確認出現信任詢問；選擇不信任後結束，沒有執行專案設定的 hook。
6. 用 Edit 在本單 Reply 寫結果與 log 路徑，最後一行寫 `**Done：** <結論>`，再以 pathspec commit 本單。

**限制：** 隔離 HOME、127.0.0.1 假端點、假金鑰；沙盒外執行 `ommd` 先設 `OMMD_TMPDIR=/dev/null`；不在真實 HOME 執行 `ommd purge`；不改真實的 `~/.config/ommd/trusted-folders`；不編輯 `REGRESS-*-triage.md`；本單不改驗收腳本；測試在前景分段執行，每段 10 分鐘以內。
**Done when：** 結果寫入並提交後，通知 lead（wD:pT）與 pm（wD:pW）。

## Reply

**qa（2026-12-23）：抽查通過。5 支都沒有停在信任對話框，同條件下 FAIL 條與舊產物相同，沒有疑似新缺陷。D-023、SA-200 的 #1 有腳本判定問題，建議另開單。**

執行環境：假 HOME、bwrap 隔離網路（只有自己的 127.0.0.1）、真實檔案系統唯讀。log 在 `/home/ubuntu/Workspace/ommd-sandbox/q/<代號>/log`，執行器與結果檔在 `/home/ubuntu/Workspace/ommd-sandbox/d114-final/`。

### 1. 執行檔

CI run 51274280941（success，head `36301a0d089aeead4da4c6c562d63e2865ef730e`）的 `ommd-bin`：

```
51a9c4f78ca8dc6a2904da610719cafc6edc35b66da803f018c0edb8096bd56b  /home/ubuntu/Workspace/ommd-sandbox/d114-final/bin/ommd
a9eede329910b2d164f86145a27db8195e08b1ab761ff4bd741033df5e433b1b  /home/ubuntu/Workspace/ommd-sandbox/d114/bin/ommd   （舊產物，沒有覆蓋）
```

### 2、3. 五支結果與舊產物比較

並行 3 支，沒有逾時，不需重跑。舊產物（head 922522365）用現行腳本重跑一次作對照。

| 腳本 | 新產物 PASS／FAIL／SKIP | 舊產物 PASS／FAIL／SKIP | FAIL 條 |
|---|---|---|---|
| D-023 | 2／1／5 `FvcV` | 2／1／5 `3Lz3` | 相同：1 |
| SA-197 | 16／0／1 `LFI0` | 16／0／1 `QREe` | 相同：無 |
| SA-200 | 2／1／6 `HCJ6` | 2／1／6 `ncU7` | 相同：1 |
| SA-255 | 8／1／0 `I0FF` | 8／1／0 `Gjwp` | 相同：1d |
| D-096 | 13／0／0 `OIE5` | 13／0／0 `wTx3` | 相同：無 |

```
rc=1 SA-200 0 秒 PASS=2 FAIL=1 SKIP=6 FAIL項=1 | 信任訊息：無 | 未帶信任：無
rc=1 D-023 2 秒 PASS=2 FAIL=1 SKIP=5 FAIL項=1 | 信任訊息：無 | 未帶信任：無
rc=0 D-096 3 秒 PASS=13 FAIL=0 SKIP=0 FAIL項= | 信任訊息：acc-D-096-6/5-untrust0/run.log,acc-D-096-6/5-untrust1/run.log | 未帶信任：無
rc=0 SA-197 6 秒 PASS=16 FAIL=0 SKIP=1 FAIL項= | 信任訊息：無 | 未帶信任：無
rc=1 SA-255 10 秒 PASS=8 FAIL=1 SKIP=0 FAIL項=1d | 信任訊息：無 | 未帶信任：無
```

- D-096 的「信任訊息」是腳本刻意測未信任的 `-p` 情境（5-未信任），內容為 `Ignoring 1 permissions.allow entry from …: this folder is not trusted`，不是對話框。
- D-096 在前一輪是 10／1／0（#5）。之後腳本已照 PM 裁決改寫（`207bbcf86`），現行版在新舊產物都是 13／0／0，差異來自腳本，不是執行檔。
- D-023、SA-200 的 #1：上表的執行沒有設 API key，ommd 印出 `no API key configured` 就結束，還沒進入正常畫面。因此另外補跑，見下。

**補跑 D-023、SA-200（假金鑰，假端點第一輪回 `bash` 工具呼叫）：** 新舊產物都進入正常畫面（`Type /help for available commands.`），並畫出 `● Bash(echo QA-OUT)` 與 `⎿ QA-OUT`，沒有信任對話框。#1 仍可能 FAIL，是腳本的判定問題，不是產品缺陷：

| 腳本 | 新產物 | 舊產物 | #1 的原因 |
|---|---|---|---|
| D-023 | 2／1／5 `9WzW` | 2／1／5 `SSJo` | 擷取的輸出混入 `^D`（stdin 結束的回顯），腳本要求的行首因此不符；位置隨時序而變：新產物這次在 `⎿` 前，舊產物在 `● Bash(` 前 |
| SA-200 | 2／1／6 `Zymd` | 3／0／6 `Stxq` | 時序造成的誤判，見下 |

SA-200 這次新舊不同，所以各重複 8 次：#1 FAIL 新產物 7 次、舊產物 4 次，兩版都會 PASS 也都會 FAIL（負載約 49）。FAIL 時的原始輸出兩版相同：

```
\r\x1b[2K⠋ Thinking (0s)\r\x1b[2K● Bash(ech…
```

`● Bash(` 之前已送出清除整行的控制碼，終端機上不會殘留 spinner；腳本的 `plain()` 直接刪掉控制碼與 `\r`，才把兩段接成一行。spinner 有沒有先畫出來取決於時序。原始輸出在各次沙盒的 `raw.txt`，清單在 `d114-final/res-rep-aud.txt`、`res-rep-aud-old.txt`。建議另開單修這兩支的 #1；本單依限制沒有改驗收腳本。

### 4. 反向驗證：拿掉信任設定，兩支都 FAIL

| 腳本 | 有信任時的 FAIL | 拿掉後的 FAIL | log |
|---|---|---|---|
| D-023 | 1 | 1、9 | `O09o` |
| SA-200 | 1 | 1、9 | `mNKC` |

```
rc=1 D-023 1 秒 PASS=1 FAIL=2 SKIP=5 FAIL項=1,9 | 信任訊息：log
rc=1 SA-200 2 秒 PASS=1 FAIL=2 SKIP=6 FAIL項=1,9 | 信任訊息：log
```

#1 有信任時也 FAIL，鑑別力來自 #9。以假金鑰與假端點重跑，拿掉信任後同樣是 1、9 FAIL，並停在信任對話框（`UJuR`、`piFO`）。

### 5. 未信任實測：8 PASS／0 FAIL，log `beEn`

專案層與使用者層都設了 hooks 與 `statusLine`，執行時會建立標記檔。腳本：`d114-final/untrusted2.py`。

```
Trust this folder?
/home/ubuntu/Workspace/ommd-sandbox/q/beEn/no/proj
Files here can run code without asking. Learn more: https://github.com/wusung/oh-my-moda/blob/main/docs/usage.md
❯ No, exit
  Yes, I trust this folder
enter to confirm · esc to cancel
ommd didn't start because this folder isn't trusted.
Run ommd again and choose Yes, or run it in another folder.
```

| 操作 | 結束碼 | 執行的 hook／statusLine | 模型請求 | trusted-folders |
|---|---|---|---|---|
| 選 No（Enter） | 1 | 無 | 無 | 未寫入 |
| Esc | 0 | 無 | 無 | 未寫入 |
| 選 Yes（對照） | 仍在執行 | `project-Stop`、`project-statusLine`、`user-Stop` | 2 次 | 寫入該專案 |

- 等待回答的期間（3 秒）三種情境都沒有執行任何標記命令，也沒有模型請求。
- 第一次執行（`07h6`）的對照不足：假端點回 400，選 Yes 後只有 `statusLine` 執行，沒有 hook。改成正常回應後重跑，才得到上表結果；兩次的 No、Esc 結果相同。
- 真實的 `~/.config/ommd/trusted-folders` 執行前後都不存在。

**Done：** 抽查通過。#693 最後版本（36301a0d0）的 5 支結果與舊產物相同，沒有停在信任對話框；拿掉信任設定後 D-023、SA-200 都 FAIL；未信任時會詢問，選 No 或 Esc 都不執行專案 hook。沒有疑似新缺陷；D-023、SA-200 的 #1 需另開單修腳本判定。
