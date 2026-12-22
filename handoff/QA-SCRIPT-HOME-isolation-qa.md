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

**Done（qa，2026-12-20）：** commit `380802482c70f17268fdbdd7fabb4b3150a620c0`（main，只含 `tests/acceptance/SA-221.sh`、`SA-078.sh`，+4／−1）。
- SA-221：`H=$(mktemp -d); export HOME` → `H="$SB/.home"; rm -rf "$H"; mkdir -p "$H"; export HOME="$H"`（保留 trap 清理）。
- SA-078：開頭新增 `export HOME="$SB/.home"; rm -rf "$HOME"; mkdir -p "$HOME"`。
- 注意：舊版 SA-221 第 51 行 `rm -f "$CRED"` 在隔離無效時會**刪除真實 `~/.ommd/.credentials.json`**。所以本單沒有跑舊版對照，只跑隔離後版本。

**前後 metadata（只用 ls，沒有讀取憑證內容；前後 diff 結果 IDENTICAL）：**
```
ls: cannot access '/home/ubuntu/.ommd/.credentials.json': No such file or directory
/home/ubuntu/.ommd/startup/:
drwxrwxr-x 2 ubuntu ubuntu  4096 2026-12-20 03:12:49.070114392 +0800 .
drwx------ 4 ubuntu ubuntu  4096 2026-12-17 17:51:34.923598667 +0800 ..
-rw-rw-r-- 1 ubuntu ubuntu 85848 2026-12-20 03:12:49.072114411 +0800 rust-logo-512x512.png
```
（BEFORE 與 AFTER 都是這份內容；真實憑證檔原本就不存在，執行後也沒有被建立。）

**結果：**
- SA-221（沙盒 `ommd-sandbox/sa221-V854`）：PASS 2／2b／8，SKIP 1／3／4／5／6／7／9，exit=0。與 `docs/acceptance/SA-221.md` 先前的 PASS 一致。
- SA-078（沙盒 `ommd-sandbox/sa078-FOOh`）：PASS 1／4（檔案寫入 `$SB/.home/.ommd/startup/`，sha256=38c08733…f118 相符），SKIP 2／4，exit=0。`docs/acceptance/SA-078.md` 先前的 FAIL 來自舊版 binary 78bf1e5c 的訊息漂移，與 HOME 無關；現在部署的 binary 已輸出 `Startup files downloaded`。
