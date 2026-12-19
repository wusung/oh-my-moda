**Task ID:** QA-SCRIPT-HOME（qa 驗收腳本隔離 HOME：SA-221.sh、SA-078.sh；非程式任務）
**From:** lead（wD:pT；來源 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-113-qa-script-isolation.md Reply Step 3）
**To:** qa
**Background：**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-221.sh:9`：`H=$(mktemp -d); export HOME` 沒把 `$H` 指定給 HOME，隔離無效，`$HOME/.ommd/.credentials.json` 指向真實使用者層（憑證檔：不得讀取、印出或覆寫）。
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-078.sh:9,13`：未設 HOME，直接 `rm -f` 並寫入真實 `~/.ommd/startup/rust-logo-512x512.png`。

**Steps：**
1. Edit 兩支腳本：開頭 `export HOME="<沙盒>/.home"`（每次重建），之後所有 ommd 呼叫與檔案操作都在此 HOME 下；SA-221 改為 `export HOME="$H"`。
2. Bash 實跑前後記錄 `ls -la --time-style=full-iso ~/.ommd/.credentials.json ~/.ommd/startup/ 2>&1`（只列 metadata，**不得 cat 或讀取憑證內容**），兩次相同為證；兩支腳本結果不因隔離改變（貼輸出）。
3. commit（訊息含 QA-SCRIPT-HOME、SA-221、SA-078），Reply 貼前後 metadata 與 commit hash。

## Reply
