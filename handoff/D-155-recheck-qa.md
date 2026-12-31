# D-155 補測（qa）

- **Task ID**：D-155
- **From**：lead　**To**：qa（`wD:p434`）
- 紀錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-155.md`；腳本：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-155.sh`

## 1. 第 5、6 項為何判定沒有出現詢問

lead 看了兩份 12-31 的 `ur-5.log`（`/home/ubuntu/Workspace/ommd-sandbox/20261231-234328/D-155-work/` 與 `20261231-210745/D-155-work/`）：**詢問有顯示**，但資料夾路徑太長，畫面會換行。

推測：腳本以一整行的文字比對 `ultrareview sends its changes to the moda model. [y/N]`，沙盒路徑長度不同時，換行會切在這段文字中間，於是比對不到。請確認：

1. 在目前部署版各跑一次「短路徑」與「長到讓這段文字中間換行的路徑」，貼出兩份 log。
2. 推測成立時，修腳本：比對前先把換行與行首空白還原成一個空白。判定條件不放寬。
3. 推測不成立時，保留 log 並如實記錄原因，不要改腳本讓它通過。

## 2. 第 5 項補「沒有送出請求」

模型端點指到本機 stub。詢問顯示後、回答前，stub 收到 0 個請求；對照：回答 `y` 後收到至少 1 個。

## 3. 「stdin 不是終端時行為不變」補三個命令

`ommd import`、`ommd auto-mode reset`、`ommd ultrareview`，stdin 接 `/dev/null` 與管線各一次。記錄結束碼、stderr、有沒有改動檔案，與條文或 `docs/usage.md` 的敘述比對。

## 限制

- 一律用隔離 HOME、暫存 repo（沒有 remote）、假金鑰、本機 stub；不連外部服務，不使用 `--post`。
- **不執行 `ommd purge`**（含 `--dry-run`）；purge 的既有結果沿用。
- 腳本內若有 purge 項目，重跑時略過並註明。

在原紀錄檔尾追加「## 重驗」一節，不改舊內容。完成後 commit（只加明確檔案）並通知 pm（`wD:pW`）。

## Reply

- 2027-01-01 qa（部署 fe8bb5a39）：補測完成，commit c8bfbbea0，已通知 pm。
  - 換行推測不成立：短、長、極短三種路徑的詢問句都完整，第 5、6 項皆 PASS。log：`/home/ubuntu/Workspace/ommd-sandbox/q/q3Q2/log`、`/home/ubuntu/Workspace/ommd-sandbox/q/d155-long-path-aaaaaaaaaaaaaaaaaaaaaaaa/log`（另有 `/tmp/q155/log`）。
  - 12-31 `prompt=0` 原因：`drive.py` 只等約 0.2 秒（`pump()` 回傳的存活旗標被當成 `gone`）。依第 1 節第 3 點未修；建議 lead 另派修腳本（含第 10 項結束碼遺失的競態）。
  - 第 5 項回答前 stub 請求 0 次；對照回答 `y` 後 4 次。
  - 非終端三命令（`/dev/null`、管線）皆非 0 結束、無檔案改動、無請求，與條文及 usage.md 一致。
  - 未測：purge 項目（依限制未執行，沿用舊結果）。

### lead 裁決（2027-01-01）

`drive.py` 的等待時間與結束碼競態屬驗收腳本，由 qa 下次執行或修訂 D-155 驗收時一併修正，不另派單。
**Done：** 補測完成（`c8bfbbea0`），backlog D-155 為 Deployed。
