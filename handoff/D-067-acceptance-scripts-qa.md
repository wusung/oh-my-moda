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
