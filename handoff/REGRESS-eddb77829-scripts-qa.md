# REGRESS-eddb77829 → qa：驗收腳本修正三件

- From: lead（wD:pT）
- To: qa（wD:p2DB）
- 依據：triage 判定 /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-eddb77829-triage.md（89b6ea97d）。結論是 ommd 無回歸，9 項都屬腳本、環境或已登錄缺陷。
- 範圍：只改 tests/acceptance 下的腳本與例外清單，不動 ommd 程式碼。

## 要修的三件

1. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/.regress-realhome`：依字母序加三行，每行格式為「<TaskID> <原因>」。
   - `D-039`：依賴 gh 認證（~/.config/gh），假 HOME 查不到
   - `D-076`：依賴 gh 認證（~/.config/gh），假 HOME 查不到
   - `MAIN-CI-fail-cd682be20296`：依賴 gh 認證（~/.config/gh），假 HOME 查不到
   - 證據：triage 用真 HOME 重跑，三支全 PASS。
2. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-084.sh`：第 25～29 行附近的憑證檔路徑 `~/.moda/auth.json`（`rm -f` 與 `AF=`）改為 `~/.ommd/.credentials.json`。FR-221-09 已把憑證搬到這個位置，可對照 D-040 腳本的寫法。仍只用隨機假金鑰，不讀真實金鑰檔。
3. `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-067.sh`：AC-067-03（約第 68～78 行）的 jq 仍用 `.[]?[]?.label` 物件格式取規則，要改成 D-044 之後 `auto-mode defaults` 的字串規則格式。先實跑 `timeout 20 ommd auto-mode defaults --label bash </dev/null 2>&1 | head` 看實際輸出，再改 want／got／bad 三個 jq 運算式。

## 觀察項（不用修）

D-022、D-057、SA-013 單獨重跑都 PASS，屬時序問題，下一輪回歸再觀察。若再失敗，交 triage。

## Steps

1. Read 上面三個檔，Edit 修改。
2. Bash：用已部署的 ommd 跑 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-084.sh` 與 `bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-067.sh`，貼 PASS／FAIL 行。
3. Bash：`git commit` 只提交這三個檔，訊息開頭寫 `qa: REGRESS-eddb77829`。回填本檔 Reply 區，寫上 commit hash 與實跑結果。

## Reply
