# 修正驗收腳本 SA-077、SA-272 → qa

**Task ID:** D-322、D-323（回歸 e3420b7ef 的誤判）
**From:** lead
**To:** qa
**Background:** 回歸 e3420b7ef 把 SA-077 AC-020-02 與 SA-272 AC-266-02 判為產品缺陷。lead 核對原始輸出後確認兩項都是腳本誤判，產品程式不改。

## 原因與改法

1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-077.sh`，AC-020-02
   - 原因：`ommd -p "test"` 已正常結束（rc=0）。輸出中的「System operational. Ready for commands.」是真實模型回覆的內容，腳本卻以 `Operational|Ready for commands|Working directory|interactive` 判定為互動模式。
   - 改法：只比對 ommd 自己印的互動畫面，例如 `Type /help for available commands`、`Welcome to oh my jet`、輸入列 `❯`，不比對模型回覆。模型改用 127.0.0.1 的 stub，寫法參考 `SA-272.sh`。
   - AC-020-01 目前只檢查「有輸出」，沒有證明進入互動模式。一併改為要求出現互動畫面。
   - `/tmp/sa077-ac1.*` 改放沙盒內。
2. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-272.sh`，第 2 項（AC-266-02）
   - 原因：互動模式在背景啟動 MCP 伺服器（REQ-319 FR-319-18），腳本把問題放在命令列，啟動後立刻送出，這時工具還沒載入。原始畫面是 `No such tool available: mcp__github__create_pull_request`，`calls.log` 是空的，沒有繞過 ask 規則。
   - 改法：啟動時不帶問題。讓 `srv.py` 在回覆 `tools/list` 後寫下記號檔，腳本等到記號檔出現、輸入列也出現後，再從 FIFO 送出 `CALL-REPO:acme-web` 與 Enter。等待設上限，逾時判 FAIL 並印出畫面。

## Steps

1. Read 上述兩個腳本與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-e3420b7ef.md` 第 1481～1489、2036～2045 行。
2. 依上面的改法用 Edit 修改兩個腳本。不放寬其他斷言。
3. Bash 在新沙盒內各執行 3 次：`bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh <沙盒> ommd`，每次都要 PASS。貼實際輸出。
4. 反向確認：SA-077 把 AC-020-02 的命令暫時改成互動啟動，須 FAIL；SA-272 把 ask 規則暫時拿掉，第 2 項須 FAIL。確認後還原。
5. 只 commit 這兩個檔，訊息以 `D-322、D-323:` 開頭。把 commit 與輸出寫在本單 Reply。
6. 若修正後仍 FAIL，貼原始畫面並通知 lead，不要改斷言讓它通過。

## Reply
