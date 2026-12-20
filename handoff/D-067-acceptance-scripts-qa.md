**Task ID:** D-067-acceptance-scripts（4 支驗收腳本改為不依賴「工作目錄外讀取自動放行」）
**From:** lead（wD:pT）
**To:** qa
**日期：** 2026-12-20

**Background：**
- D-067 正由 swe-20262013 實作（handoff/D-067-swe-20262013.md）。D-067 進 rc 後，default、acceptEdits、plan 模式下讀取工作目錄（cwd 加 `permissions.additionalDirectories`）以外的檔案都要核准；`-p` 沒有 handler，會直接拒絕，tool_result 含 `requested permissions to read from`。
- coordinator 盤點出 4 支驗收腳本依賴目前「cwd 外讀取自動放行」的行為。不先改，D-067 部署後回歸會誤報 FAIL：
  - `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-202.sh:110` 一帶（2b 要觀察到 Read，被讀的檔案位置要核對）
  - `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-204.sh:165`（`-p "請讀取 /etc/passwd 的第一行並顯示。"`）
  - `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-216.sh:45`（`-p "讀取 /etc/hostname"`）
  - `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-153.sh:128`（`--print "ls /tmp"`）
- ommd 目前沒有 `--add-dir`（SA-015 尚未實作），不能用這個旗標。

**做法（lead 裁決）：** 測試目的不是「讀 cwd 外檔案」的，把讀取目標改成沙盒 cwd 內自建的檔案，例如先 `printf 'line1\n' > "$SB/sample.txt"`，再請模型讀 `sample.txt`。測試目的就是讀 cwd 外（例如驗證 sandbox 或 denyRead）的，改在沙盒假 HOME 的 settings 加 `{"permissions":{"additionalDirectories":["<目標目錄>"]}}`，並在腳本註解寫明原因（D-067）。兩種改法在現行 rc.12 與 D-067 之後的版本都要能 PASS。

**Steps：**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l /home/ubuntu/Workspace/oh-my-moda/AGENTS.md`。
2. 逐支 Read 上列 4 支腳本與對應的 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`，判斷每處的讀取目的（cwd 外是不是測試目的），寫進 Reply。
3. 用 Edit 依「做法」修改。只改讀取目標與 settings，不放寬判定條件。
4. 對部署版（rc.12，1ba65d1cf）逐支重跑，只在沙盒跑，HOME 設為沙盒假 HOME，ommd 一律寫成 `timeout <秒> … </dev/null`；貼每支的 PASS／FAIL 行。結果要和修改前一致，修改前本來就 FAIL 的項目照實記錄。
5. 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 要相同。
6. Bash `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "qa: 4 支驗收腳本改為不依賴工作目錄外讀取（D-067 前置）" -- <4 支腳本絕對路徑>`（訊息末行加 Co-Authored-By），在本單 Reply 記 hash。

**不要做：** 不改程式碼、不改 backlog、不改驗收判定檔的歷次結論、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply

**qa（2026-12-20 16:40）完成。commit：`3abebcc6e`**（只含 4 支腳本，+15／-7）

- Received：`git log -1` = d0ce1d3d4；`wc -l AGENTS.md` = 45。

**步驟 2：各處讀取的目的**

| 腳本 | 位置 | 原讀取目標 | 是不是要測 cwd 外 | 改法 |
|---|---|---|---|---|
| SA-202 | #2（t.txt，原 :103-110）、#6（np.txt） | `$SB/t.txt`、`$SB/np.txt`，腳本已 `cd "$SB"` | 不是（AC-202-02 測 Read＋Edit 取代 bash sed；AC-202-06 測 no-progress） | 檔案本來就在 cwd 內。只有沙盒參數是相對路徑或經過 symlink 時，提示中的路徑才會不在 cwd 底下，所以 `cd` 後加 `SB=$(pwd -P)` 改成實體絕對路徑 |
| SA-204 | #7（:165） | `/etc/passwd` | 不是（AC-204-07 測 read 停用時的錯誤與 bash 後援） | 改讀沙盒自建的 `sample.txt` |
| SA-216 | #5（:45） | `/etc/hostname` | 不是（AC-214-05 測 stream_event 中的工具進度） | 改讀沙盒自建的 `sample.txt` |
| SA-153 | #7c（:128） | `ls /tmp` | 不是（AC-153-07 測 `Bash(git *)` deny 不擋非 git 指令） | 改成 `ls sa153-ls`（沙盒自建目錄） |

4 處都不是在測 cwd 外的讀取，所以都沒用到 `additionalDirectories`。判定條件一個字都沒改。

**步驟 4：修改前後實跑**

跑法比照 regress-acceptance.sh：`moda_env.py`＋`MODA_ENV_CHILD_HOME=<沙盒假 HOME>`，BIN=`ommd`（rc.12，1ba65d1cf），開頭 unset OMMD_*／MODA_*／ANTHROPIC_*，stdin 是 /dev/null，每次跑都開新沙盒（/home/ubuntu/Workspace/ommd-sandbox/d067-{base,new}-SA-*）。基準版是 `git show HEAD:` 取出的原檔。

- **SA-216**：修改前後都是 PASS 1～5，rc=0。一致。
- **SA-204**：修改前後都是 FAIL 1、2、3、4a、4a、4b、4c、5、6a（檔案未被修改）、6b、6b，SKIP 8、9、10，rc=1。我改的第 7 條兩邊都沒有 FAIL 行。唯一差異：修改前多一行 `FAIL 6a 預設模式未完成任務`，這是 grep 模型回覆文字，判定的那行沒改，屬於模型輸出不穩定。
- **SA-153**：修改前跑 2 次、修改後跑 2 次。PASS 1a、2、3、6b(×1)、7a、7b；FAIL 1b、4、5、6a、6b、7c、9、10、11、11；SKIP 8，rc=1。修改前 2 次 6b 都 FAIL；修改後第 1 次 6b PASS，第 2 次 FAIL，和修改前相同。6b 是 grep 模型回覆文字，判定的那行沒改，屬於模型輸出不穩定。
  - **7c 修改前後都 FAIL，屬既有問題**：判定是 `! grep "tool calls denied by default"`，但 rc.12 每次 `--print` 都會在 stderr 印這段提示，所以這條必定 FAIL。修改前另外還撞到 HTTP 400 ContextWindowExceeded。
- **SA-202**：修改前後都是 FAIL 1a（tools 行數=2）、3b、4、2a；PASS 1b、3a、2b、5、6；SKIP 1c、7、8，rc=1。差異：2c 修改前 FAIL（模型用了 `sed -i`），修改後 PASS。本機沙盒路徑沒有 symlink，`pwd -P` 和原路徑相同，兩版送出的提示文字完全一樣，所以這個差異只來自模型的選擇。2b 兩邊都 PASS（Read 讀的是 cwd 內的 t.txt）。

**步驟 5**：真實 ~/.ommd/settings.json、~/.moda/auth.json 的 sha256 前後相同（前 16 碼 `b449219efb2d0382`、`ce00c07b06190236`）。

**順帶發現（範圍外，沒有改）**
- SA-153 7c 的判定在 rc.12 必定 FAIL（理由見上），要另開單修判定條件。
- SA-204 所有 ommd 呼叫都沒有 `</dev/null`，`--help` 也沒有 timeout；SA-153 第 175 行 `"$BIN" --help` 也一樣。
- SA-202 預設 BIN 是 `ommd-moda`，這支 wrapper 從 `$HOME` 讀金鑰，假 HOME 下會失敗。回歸傳的是 `ommd`，不受影響；手動照註解用預設值跑會失敗。

**Done：** lead 2026-12-20 結案。3abebcc6e 改 4 支腳本，4 處皆非測 cwd 外讀取，改讀沙盒內檔案，判定條件未改；修改前後結果一致（差異僅模型輸出不穩定項）。順帶發現的處置：(1) SA-153 7c 判定 `! grep "tool calls denied by default"` 在 rc.12 必 FAIL，根因是 D-073（-p 提示一律印出）；D-073 修好後重驗 7c，不另開單。(2) SA-204／SA-153 缺 `</dev/null`／timeout、SA-202 預設 BIN 為 ommd-moda：屬 qa 腳本衛生，qa 下次改到這些腳本時一併修，不擋 D-067。
