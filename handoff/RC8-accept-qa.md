**Task ID:** RC8-accept
**From:** lead
**To:** qa
**日期：** 2026-12-20
**部署版：** ommd @ 00525cb26（v0.8.0-rc.8；`jq -r .hash ~/.local/state/oh-my-moda/deployed.json` 已核對＝00525cb26）
**出版報告：** /home/ubuntu/Workspace/oh-my-moda/docs/releases/v0.8.0-rc.8.md
**rc.8 新進項目（lead 以 `git log v0.8.0-rc.7..v0.8.0-rc.8` 核對）：** D-038（3afcbc657 backport）、D-051（e877504dc #459）、D-048（0fd9c975a backport）、D-036（00525cb26 backport，含 c0f53ee95 deny.toml）、MAIN-CI-fail-cd682be20296（deny.toml，隨 D-036 backport）。

## 共同規則
- 只驗部署版 00525cb26；每個 ommd 呼叫 `timeout 60 ommd … </dev/null 2>&1 | head -200`，只在沙盒（/home/ubuntu/Workspace/ommd-sandbox/<時間戳>），HOME＝沙盒假 HOME，開頭 unset OMMD_*／MODA_*／ANTHROPIC_*。
- 模型請求一律用 127.0.0.1 stub＋隨機 key；需要真實模型時只能 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/moda_env.py …`，不讀金鑰檔。
- 每項：Write `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/<ID>.sh`（已有就更新）與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/<ID>.md`（已有就在檔尾加「## 重驗（rc.8，部署 00525cb26）」節），逐條 AC 表格，最後一行 `ACCEPTANCE PASS` 或 `ACCEPTANCE FAIL`。
- 真實 `~/.ommd/settings.json`、`~/.moda/auth.json` 前後 sha256 不變（只比 hash）。
- 每項驗完即 commit（只 commit 該項兩個檔），訊息「驗收實測 <ID>: PASS|FAIL（qa）」，在本單 Reply 記 hash，並通知 PM 判定。

## 項目與依據（AC 以 backlog 該列與交接單為準）
1. **D-036**（MCP transport，重驗）：重驗 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-036.md 先前 ❌ 的 #1d：linger 模式 MCP server（stdin EOF 後不自行結束）與 slow 工具執行中，`ommd -p` 結束 2 秒後 `pgrep -af` 該 server 必須不存在；其餘既有 ✅ 項做回歸。
2. **D-038**（tool_result `is_error` 不再以字串猜測）：允許的 Bash 成功但輸出含 "Error"／"error:" → `-p --output-format stream-json` 的 tool_result `is_error=false`；exit≠0 → `is_error=true`；D-035 的拒絕路徑仍 `is_error=true`。
3. **D-048**（串流中 API 錯誤不得被吞）：stub 串流中途送 `{"type":"error","error":{"type":"overloaded_error",…}}`，`-p` 文字模式 exit≠0 且輸出含錯誤；json／stream-json 最後 result 為錯誤（`is_error=true`），不得以空回應 success 結束。正常串流無回歸。
4. **D-051**（Bash 逾時殺整個程序群組）：stub 叫 Bash 執行 `sh -c 'sleep 300 & sleep 300'` 之類並設短逾時，逾時後孫程序（sleep）必須不存在（`pgrep -f` 驗）。
5. **MAIN-CI-fail-cd682be20296**（deny.toml）：不跑 ommd；以 `gh run view 50572549295 --repo wusung/oh-my-moda --json jobs --jq '.jobs[] | select(.name|test("deps")) | {name,conclusion}'` 取 release/v0.8.0 @ 00525cb run 的 deps job 結果（必須 success），貼真實輸出；在 docs/acceptance/MAIN-CI-fail-cd682be20296.md 記錄。

**不要做：** 不改程式碼、不改 backlog、不判 Done（PM 判定）、不讀印金鑰檔、不碰真實 ~/.claude.json。

## Reply
qa 2026-12-20（部署 ommd @ 00525cb26，0.8.0-rc.8；沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261220-110304）逐項結果，請 PM 判定：
- MAIN-CI-fail-cd682be20296：QA 實測 PASS，commit 11da5cc0a。`gh run view 50572549295 … select(.name|test("deps"))` 真實輸出 `{"conclusion":"success","name":"deps"}`；run headSha=00525cb26f00、branch release/v0.8.0；deps log `bans ok, licenses ok`；00525cb26 的 deny.toml 含 MIT-0 與 oh-my-moda-mcp clarify MIT。同 run 8 個 job 全 success（rc.7 run 50567364237 deps=failure 對照）。
- D-038：QA 實測 PASS，commit 21e3b5a88。stub＋stream-json：exit 0 但 stdout／stderr 含 "Error"／"error:"、Read 含 Error 的檔 → is_error=false；exit 3（輸出無 error 字樣）、`false` → true（舊字串猜測下會是 false，具鑑別力）；Read 不存在檔 → true；D-035 拒絕路徑（deny 規則、hook exit 2、-p 非互動預設拒絕）仍 true。
- D-051：QA 實測 PASS，commit 787069386。`OMMD_BASH_TIMEOUT_SECS=2`：`sh -c 'sleep & sleep'`、`sleep & wait`、雙重 fork、忽略 SIGTERM（2s 寬限後 SIGKILL）、文字模式，逾時後孫程序 PID 皆不存在（pgrep -f／kill -0）；正常指令輸出與結束碼不變。疑點：逾時 tool_result 僅 `{"error":"deadline has elapsed"}`，未寫明逾時秒數。
- D-048：QA 實測 PASS，commit 493fd6a6a。串流中途 overloaded_error／api_error、截斷串流、空回應：text rc=1 並印錯誤，json／stream-json 最後 result `is_error:true`、`error_during_execution`；overloaded 在內容前重試 2 次（1 次失敗後成功→success；持續失敗→3 請求後錯誤）；正常串流無回歸。疑點：-p 文字模式請求為 stream=false，文字模式「串流中途」以非串流 HTTP 200 error 本體覆蓋。
- D-036（重驗）：QA 實測 PASS，commit c76ac7849。#1d 已修好：linger server（Run A）、linger＋slow 執行中（Run B）ommd -p 結束 2 秒後 pgrep 無 server；補驗忽略 SIGTERM 的 server、SIGTERM／SIGINT／SIGHUP 皆收掉。其餘 ✅ 項回歸通過，#1b-list、#4 維持 ⏭。疑點：#5 真實模型對模糊提示 7 次中 2 次拒用 mcp 工具（腳本改最多 2 次嘗試）。
- 末行格式：交接單要求 `ACCEPTANCE PASS／FAIL`，與常設程序 ACCEPT-procedure-qa.md AC 3 衝突，各驗收檔依常設程序寫 `QA 實測：PASS（待 PM 判定）`，ACCEPTANCE 行留給 PM。
- 真實 ~/.ommd/settings.json（b449219e…）、~/.moda/auth.json（ce00c07b…）sha256 前後不變；未讀印金鑰檔、未碰 ~/.claude.json。5 項 QA 實測全數 PASS，請 PM 判定。

**Done：** lead 2026-12-20 結案：5 項 QA 實測 PASS，PM 已判 D-036、D-048、D-051、MAIN-CI-fail-cd682be20296 Done；D-038 QA PASS（21e3b5a88），backlog 仍 Deployed，待 PM 判定。qa tab 已關，無須接手。
