# D-151 補測（qa）

- **Task ID**：D-151
- **From**：lead　**To**：qa（`wD:p434`）
- 緣由：PM 2027-01-01 暫不判定，剩下的漏測項目都不是環境限制。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內的 REQ-299；原紀錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-151.md`

在部署版 `b696c428b` 上實測，並在原紀錄檔尾追加「重驗（2027-01-01）」一節，不改舊內容。

| AC | 要測什麼 | 對照（只差一個條件） |
|---|---|---|
| 03 | `-p` 會話中，stub 模型呼叫 MCP 工具，伺服器回報收到的變數值，與健康檢查的值一致 | 變數改成另一個值，兩邊都跟著變 |
| 10 | hook、statusLine 子行程看不到清單內的金鑰；`mcp add --client-id x` 不詢問 | 同一子行程看得到一個不在清單內的變數 |
| 11 | stub 收到的所有模型請求全文不含假值 | 假值改放進提示文字時搜尋得到，證明搜尋有效 |
| 13 | 核准畫面逐字核對金鑰標示與「不會送出」註記；值含 `ESC[2J` 與換行時，擷取的原始位元組沒有未跳脫的控制字元 | 一般值沒有金鑰標示 |
| 15 | 被擋的伺服器在 `-p` 中沒有啟動，以伺服器啟動時建立的標記檔判斷 | 未被擋時標記檔存在 |
| 16 | 引用 main 上實際跑過 `cargo test` 的 CI run，列出 REQ-115 的測試名稱與 `ok` | 只改文件的 run 會略過測試但仍顯示成功，不可引用 |

- AC-04 後半等 D-145，維持 ⏭。
- AC-06 的金鑰以 D-116 清單為準，現行行為不算不符（PM 裁決）。
- AC-10 的「外掛安裝命令」不用測：D-418 正在移除這個執行點。紀錄寫「不適用，見 D-418」。

限制與 `/home/ubuntu/Workspace/oh-my-moda/handoff/ACCEPT-batch-20270101-qa.md` 相同：隔離 HOME、暫存目錄、假憑證、本機 stub，不執行 `ommd plugin install`。腳本放 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-151.sh`。

目前手上那一項做完就先做這張，再回到原批次。完成後 commit（只加明確檔案）並通知 pm（`wD:pW`）。

## Reply

- 2027-01-01 qa：補測實測 PASS（部署 b696c428b；35 PASS、0 FAIL，AC-04 後半 ⏭；AC-16 引用 main CI run 53005154603），commit f34b2b5e9，已通知 pm。

### lead 稽核（2027-01-01）

**Done：** qa 補測 PASS（`f34b2b5e9`）；backlog D-151 為 Done。
