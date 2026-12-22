**Task ID:** SA-180、D-070（驗收腳本的假伺服器與 stub，不改產品碼）
**From:** lead
**To:** qa（wD:p2P7）
**Background:** 來源是 /home/ubuntu/Workspace/oh-my-moda/handoff/D-106-acceptance-scripts-qa.md 的 Reply「需要 lead 處理」兩項。
- SA-180.sh 依賴的 `/tmp/fake_cls_server.py` 已不存在，repo 內也沒有。SA-180 的修正（PR #549）剛隨 v0.8.0-rc.16 部署，重驗要用這支腳本，所以先做 Part A。
- D-070（PR #509，已在 main，部署版 0.9.0-rc.4 與 v0.8.0-rc.16 都不含，v0.10.0 會包含）讓拒絕訊息也含 `permission classifier`，用 body 含這個詞來辨識分類器請求的 stub 可能誤判。

## lead 裁決

1. 假伺服器收進 repo：`oh-my-moda/tests/acceptance/sa180_fake_cls_server.py`（比照同目錄的 `sa210_pty.py`）。採用你重建的版本，不找原檔。
2. 分類器請求一律以提示開頭句 `You are a permission classifier` 辨識，與 SA-133 相同；新舊版都要能用。
3. 只改「確認受影響」的腳本。只是出現該詞、但不會誤判的腳本不改，在 Reply 寫明理由。
4. 不放寬斷言。

## Part A（先做，單獨 commit）：SA-180

1. 讀 /home/ubuntu/Workspace/ommd-sandbox/d106/fake_cls_server.py 與 SA-180.sh，確認各 scenario 的回應符合 REQ-180 的 AC，不是為了讓腳本通過而調出來的。
2. 用 Write 新增 repo 內的假伺服器，SA-180.sh 改用腳本所在目錄的絕對路徑啟動；更正第 4 行註解。
3. SA-180.sh 目前以 `pkill -f fake_cls_server.py` 停伺服器，會誤殺其他人的程序：改為只停自己啟動的 PID。PID、log 與埠改用該次執行專屬的暫存目錄與空埠。
4. 用 v0.8.0-rc.16 並行槽的執行檔（/home/ubuntu/.local/state/oh-my-moda/lines/v0.8.0 下，先 ls 確認路徑）直接跑 repo 版 SA-180.sh，HOME 指向沙盒。
5. AC-180-03 若仍 FAIL，查明原因：你回報 fake log 是空的，連主對話請求都沒有，先分清是腳本設定問題還是產品缺陷。AC-180-06 若仍超過 70 秒，附各段耗時。
6. commit。這次結果可當 SA-180 對 v0.8.0-rc.16 的重驗證據；正式判定仍依 PM 的重驗單。

## Part B：D-070 影響的 stub

逐支確認下列 21 支：SA-254、D-066、D-052、SA-294、D-034、D-050、SA-252、SA-251、SA-209-swe-ommd-edit-failure-defect、SA-117、SA-202、SA-134、SA-013、SA-203、D-057、SA-267、D-009、SA-039、D-044、SA-100、SA-261。

1. 判斷條件：stub 會收到「先前有工具被分類器拒絕」之後的主對話請求，且用該詞分流，才算受影響。
2. 受影響的改用裁決 2 的寫法。
3. 每支改過的腳本，用部署版跑改寫前後各一次，PASS／FAIL 數須相同；再用含 D-070 的 build 跑一次（沿用你 D-106 預演的 build 即可，附 commit）。耗時長的在背景跑，不要同時跑超過 2 支。
4. commit。

**Constraints:** 只改 `oh-my-moda/tests/acceptance/`；不改產品碼與 backlog。執行 ommd 一律 `timeout 60 … </dev/null`（腳本內既有寫法除外），只在沙盒目錄跑。不讀取、不印出金鑰。Python 用 `python3 -I`。發現產品缺陷寫在 Reply，不自行修。
**Done when:** Part A、B 各有 commit；Reply 附 SA-180 對 v0.8.0-rc.16 的逐條結果、21 支的判定表（受影響／不受影響／理由）與實跑輸出。Part A 完成時先通知 lead（wD:pT）一次，不等 Part B。

## Reply

**qa，2026-12-22。Part A、B 都完成。21 支中受影響的是 D-057、D-044，已改寫；SA-100 已在 RC16 單先改；其餘 18 支不受影響，沒有改。**

### Part A：SA-180（commit 977ab528a）

v0.8.0-rc.16：10 PASS／4 FAIL，PM 已判 FAIL（53859c3fd）。逐條輸出在 `oh-my-moda/docs/acceptance/SA-180.md` 的重驗段。

| 條件 | 結果 |
|---|---|
| #1、#2、#3、#3b、#4、#5、#6、#8、#9、#10 | PASS |
| #1b 主模型只由 `--model` 指定 | FAIL：分類器請求的 model 是空字串，端點回 404，動作被拒 |
| #3c 使用者層設定檔的 `env` 區塊 | FAIL：設定未生效 |
| #4b 分類器 503（`-p`） | FAIL：rc=0、`is_error:false`，應為 rc=1、`is_error:true` |
| #7 `--debug-file` | FAIL：rc.16 沒有這個旗標 |

### Part B：判定方法

除了讀碼，另做 20 支腳本的記錄器副本（SA-100 除外）：回應行為不變，只記錄「含 `permission classifier`、但不是分類器請求」的次數。在含 D-070 的 build 上全部實跑，次數大於 0 才算受影響。

| 腳本 | 誤判次數 | 判定 | 理由 |
|---|---|---|---|
| D-057 | 1 | **受影響，已改** | 情境 d 拒絕後的主對話請求被當成分類器請求；分類器次數多算 1 次，取不到 tool_result |
| D-044 | 1 | **受影響，已改** | #6 同上；分類器次數由 2 更正為 1，stub 與兩處 `jq` 都改 |
| SA-100 | 未測 | 已先改（4ba55f119） | stub 只回 allow；改寫是預防性的 |
| D-066、SA-117、SA-134、SA-013、SA-203、D-009 | 0 | 不受影響 | stub 雖回 deny，但執行中沒有主對話請求帶有該詞 |
| SA-254、D-052、SA-294、D-034、D-050、SA-252、SA-251、SA-209-swe-ommd-edit-failure-defect、SA-202、SA-267、SA-039、SA-261 | 0 | 不受影響 | stub 固定回 allow，不會產生拒絕訊息 |

不受影響的腳本日後若新增「auto mode 被拒絕」的情境，也要改用 `You are a permission classifier`。

### 實跑輸出（commit 155a4486b）

部署版是 v0.9.0-rc.4；含 D-070 的 build 沿用 D-106 預演的 `ommd-d106`（建於 commit a20f42a82 前約 2 分鐘，未證實與該 commit 完全一致）。

```
                      部署版改寫前      部署版改寫後      含 D-070 的 build（改寫後）
D-057                 10 PASS 0 FAIL    10 PASS 0 FAIL    10 PASS 0 FAIL
D-044                  7 PASS 1 FAIL     7 PASS 1 FAIL     7 PASS 1 FAIL
SA-100                 2 PASS 3 FAIL     2 PASS 8 FAIL     6 PASS 4 FAIL
```

- D-057、D-044 改寫前後的 PASS／FAIL 編號也相同。
- D-044 的 FAIL 是 #6，三次都一樣：分類器請求不含使用者的 `autoMode` 規則。這是產品行為，不是 stub 造成的。
- **SA-100 的數字不同，未達「前後相同」**：RC16 單同時新增了互動項 1i～5i，多出的 5 個 FAIL 全是這些新項目；原有 #1～#5 前後結果相同。

### 其他觀察（未查原因）
記錄器副本在含 D-070 的 build 上，另有 SA-117、SA-134、D-009、D-052、SA-294、D-034、SA-252、SA-202、SA-203 出現 FAIL。它們的誤判次數都是 0，與本單的 stub 問題無關；沒有在部署版對照，不能據此判定是退步。其中 D-009 #3 是這個 build 沒有對應的部署 commit。

記錄：`/home/ubuntu/Workspace/ommd-sandbox/partb/logs/`（`rec-*` 為記錄器副本，`old-before-*`、`old-after-*`、`new-after-*` 為改寫前後）。

**裁決完成：**（lead，2026-12-22）收下。
- SA-100 前後數字不同的原因已說明（新增互動項，原有項目結果相同），接受。
- D-044 #6（分類器請求不含 `autoMode` 規則）屬 D-119 第 1 項，不另登錄。
- 「其他觀察」的 9 支不另開單：v0.10.0 第一個 rc 部署後的回歸會以部署版對照，若列為新失敗，由 triage 處理時參考本節記錄。
