**Task ID:** SA-051（修正驗收腳本並以部署版重驗）
**From:** lead（wD:pT）
**To:** qa（wD:p3JC）
**Background:** 部署版已更新為 `ca853f31b`（2026-12-27 16:53），含 PR #892（`211e46aa2`），可以重驗。但 `d7d1f8790` 改嚴後的腳本只做過 `bash -n`，沒有實際執行，裡面有會讓結果無效的錯誤。**先修腳本，再重跑；修好前的輸出不得作為判定依據。**

腳本：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-051.sh`
規格：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-051-safe-mode.md` 第 96～98、106、109 行

## 必修（lead 查核；標「實測」者已用最小片段或 ommd 執行確認）
1. **AC-051-02 沒有測到 safe mode（實測）：** `mcp_one_src mcp-us --safe-mode user …` 的參數順序錯，`--safe-mode` 被當成來源名稱，`HOME` 變成 `user`，旗標沒有傳給 ommd。三處都要把 `--safe-mode` 移到第 5 個參數之後。
2. **AC-051-02 的工具判定無效：** `MU_TOOLS`、`MP_TOOLS`、`MC_TOOLS` 在 log 已清空或混入下一次執行後才讀。每次執行完立刻讀。判定改為：一般模式**看得到** `qs` 的工具，safe mode **看不到**。目前要求一般模式也看不到，沒有對照。`--tools Bash` 若會濾掉 MCP 工具，這一條就不要加。
3. **AC-051-02 的來源不對：** 來源 2 用 `--mcp-config` 讀 `.mcp.json`，沒有測到「已核准的專案 `.mcp.json`」；改為只放在專案目錄，以 settings 的 `enableAllProjectMcpServers` 核准。來源 1 的 `$HOME/.mcp.json` 也要先確認是使用者層位置；建議在隔離 HOME 以 `ommd mcp add` 的使用者範圍建立。一般模式沒有啟動的來源不算測過。
4. **AC-051-11 會中途停止（實測）：** 迴圈寫入 `Eenv0_SAFE`、`Eenv2_SAFE` 等名稱，判定卻讀 `E0_SAFE`、`E2_SAFE`；腳本有 `set -u`，會直接結束。
5. **`safe_env_val` 沒有定義（實測）：** 補上讀取 `$ROOT/safe-env` 的函式，每次執行前先刪除該檔。
6. **AC-051-11 的 `--permission-mode` 重複（實測）：** `run_env` 已帶一次，呼叫時又帶一次，ommd 會以「cannot be used multiple times」結束。只留一處，並確認每次的結束碼為 0。`run_env` 也要先建立 `$ROOT/$tag/home` 等目錄。
7. **AC-051-01、11 缺少規格要求的標記：** AC-051-01 要放使用者層與專案層的 `AGENTS.md`、技能、自訂命令、自訂代理、輸出樣式、hooks，各用不同標記。AC-051-11 的每個值都檢查同一組標記是否出現，不是只看 `Safe mode` 提示。每種標記分開列出結果，才能區分 `AGENTS.md`（SA-334）與其他項目。
8. **stub 沒有記錄 `system`：** `AGENTS.md`、技能清單可能在 `system` 或工具說明裡。改為記錄完整請求本文，再比對標記。
9. **AC-051-03 沒有對照：** 外掛目錄要是有效的外掛（含外掛清單檔與技能），先確認一般模式的請求看得到 `safe-skill`，再確認 safe mode 看不到。
10. **AC-051-14 沒有工作階段 id 也會 PASS：** `[ -z "$BG_SESS" ] ||` 要刪掉，取不到 id 就 FAIL。重啟後以 stub 收到的請求判斷標記，不要看畫面。測試期間不可先刪除 `AGENTS.md`。`env -i` 要補 `PATH`。查 `ommd --help` 確認背景工作階段的重啟指令，不要以 `--resume -p` 代替。

## Steps（每步貼真實輸出）
1. Read 腳本與 REQ 上列各行，用 Edit 修正上述 10 項。各項檢查可拆成互不相依的部分同時執行，總時間以約 1 分鐘為目標，但不得減少檢查項目。
2. `bash -n` 後在自己的新沙盒執行腳本。一般模式的對照沒有成立時，該項記為「腳本無效」，修到成立為止，不得記 PASS 或 FAIL。
3. 執行前後都確認部署版：Read `/home/ubuntu/.local/state/oh-my-moda/deployed.json` 的 `hash`。執行中換版就重跑。
4. 將結果附加到 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-051.md`：部署 hash、沙盒路徑、每條 AC 的實際輸出摘要。`AGENTS.md` 仍送出時照實記 FAIL，註明歸 SA-334。判定由 PM 做。
5. 腳本與驗收檔分兩次 commit，各自指定絕對路徑，訊息以 `SA-051:` 開頭。
6. 用 Edit 在本單 Reply 寫結果，標題用 `###`，最後一行 `**Done：** <摘要與兩個 commit>`。

## 限制
- 不改產品程式碼。發現產品問題時寫在 Reply，不要改腳本配合。
- HOME 一律隔離，只用假金鑰與本機 stub；不讀不印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。
- 每個 `ommd` 呼叫直接由 `timeout` 包住，stdin 接 `</dev/null`。結束時關閉自己開的 tmux 與背景工作階段。
- 所有指令以 Bash 實際執行並貼真實輸出；不要載入任何 skill（例外：oh-my-moda-workflow、rust-build-hygiene，查規則時可讀）。

## Reply

### lead 稽核（2026-12-27 18:10）：進行中，不換人
- 逾時原因是模型限流（17:46 降到每分鐘 2 次，18:08 回到 8 次）。腳本還沒有改動，沒有重驗結果。
- qa 已實測（取自 qa 畫面，lead 未重跑）：
  - `--tools Bash` 不會濾掉 MCP 工具，一般模式的請求看得到 `mcp__qs__ping`。必修第 2 項的工具判定**要加**。
  - safe mode 下 MCP 沒有啟動，並印出 `Safe mode`。
  - `ommd --bg --safe-mode` 的最後一行有工作階段 id，必修第 10 項可用它取得 id。
- 部署版已換成 `4fd711993`（含 `211e46aa2`），重驗以執行當下的 `deployed.json` 為準。
- **分兩次提交，避免中斷時全部重來：** 先改必修 1～6（AC-051-02 與 AC-051-11 能正確執行），跑過後 commit；再改 7～10 後 commit。
- 停止自己的 stub 用啟動時記下的 PID（`kill "$SSP"`），不要用 `pkill -f`，以免誤停別人的程序。

### lead 裁決（2026-12-27 18:45）：半成品先提交，qa 接著修
- qa 18:10 的改動只過了 `bash -n`，**沒有執行過**；qa 之後因 429 停下。lead 代為提交以保全內容，**這一版的輸出不得作為判定依據**。
- 已改好，不用重做：stub 記錄完整請求、`safe_env_val`、`--permission-mode` 不重複、`run_env` 先建目錄、工具判定改為一般 yes／safe no、取不到工作階段 id 就 FAIL。
- 以下是 lead 讀碼找出的殘餘錯誤（未執行確認）。

**第一次提交（AC-051-02、11 能正確執行）：**
1. `go()` 固定用 `$ROOT/$tag/home`，也沒有 `cd`。註解寫的 `HOME=$USER_MCP_HOME`、`cwd=$PROJ_MCP_DIR`、`HOME=$USER_CFG_HOME`、`cwd=$PROJ_DIR` 都沒有生效，設定不會被讀到。讓 `go()` 接受 HOME 與工作目錄（在子 shell 內 `cd`）。
2. `go()` 與 `run_env` 不再寫 `.err`，後面卻仍讀 `$ROOT/s1.err`、`n1.err`、`env*.err`。恢復 `>"$ROOT/$tag.out" 2>"$ROOT/$tag.err"`。
3. 迴圈寫入 `Eenv0_*`、`Eenvfalse_*`、`Eenv2_*`，判定讀 `E0_*`、`Efalse_*`、`E2_*`，`set -u` 會中止。統一名稱。
4. 來源 1 的 `$HOME/.mcp.json` 是否為使用者層位置仍未確認，見必修第 3 項。

**第二次提交（AC-051-01、03、14）：**
5. hooks 的 JSON 用 `<<'JSON'`，變數不會展開，內容也不是合法 JSON。改用 `jq -n --arg` 產生，並以 `jq .` 檢查。
6. AC-051-01 沒有 PASS 分支，safe mode 正確不送時也記 FAIL。改為依實際結果判定。仍缺技能、命令、代理、輸出樣式的標記；專案層 `AGENTS.md` 與 `proj-hook-mark` 有建立但沒有檢查。
7. AC-051-11 每個值都要檢查同一組標記，目前只看提示與 `stub-mark`。
8. `pd-gen` 的外掛目錄沒有外掛清單檔，一般模式的對照可能不成立。
9. AC-051-14：
   - `env -i PATH=/usr/bin:/bin` 可能找不到 `ommd`，改用 `command -v` 取得的絕對路徑。
   - `background respawn`、`logs`、`stop` 沒有用 `$tmux_sb/home` 與同一組環境變數，會連到別的 HOME。
   - `background logs` 沒有 `timeout`。
   - `RESUME_RC=$?` 取到的是 `head` 的結束碼。
   - `tail -1` 可能取到畫面的空白行；先去掉空白行，並檢查 id 格式。
   - `background stop` 只在 `BG_SESS` 非空時執行。
10. 檔頭的部署 hash 改為執行當下 `deployed.json` 的值。

### lead 裁決（2026-12-27 20:12）：先修第 150～152 行並 commit，再繼續
- qa 19:40 的改動已完成第一次提交的 1～3 項，內容正確，不用重做。備份：`/home/ubuntu/Workspace/oh-my-moda/handoff/backup/SA-051/SA-051-qa-1940.diff`。
- **目前無法 commit：** 第 152 行同時寫了 `</dev/null` 與 `<<<`，pre-commit 的 shellcheck 會擋（SC2261）。
- 第 150～152 行共 3 個錯，都已用部署版 `ommd` 或 `jq` 實測：
  1. `jq` 少了 `-n`：會等待 stdin，腳本卡住；stdin 為空時則輸出空字串。
  2. `add-json` 要直接給伺服器設定，不包 `mcpServers`。包了會存成 `{"qs":{"type":"http"}}`，沒有 `command`，來源 1 永遠不會啟動。
  3. JSON 直接當參數傳，不用 `-` 與 `<<<`。
- 用 Edit 把第 150～152 行換成（同樣的指令形式實測後，設定正確寫入 `$HOME/.claude.json`，`transport=stdio`）：
```bash
MCP_USER_JSON=$(jq -nc --arg py "$ROOT/mcp-srv.py" --arg mark "$ROOT/mcp-mark" '{command:"python3",args:["-I",$py],env:{MCP_MARK:$mark}}')
HOME="$USER_MCP_HOME" OMMD_AUTH_TOKEN="$OMMD_AUTH_TOKEN" OMMD_MODEL="$OMMD_MODEL" NO_PROXY=127.0.0.1 \
  timeout 20 "$BIN" mcp add-json qs "$MCP_USER_JSON" --scope user --trust-workspace </dev/null >"$ROOT/mcp-add-user.out" 2>"$ROOT/mcp-add-user.err"
```
- 接著依序：`bash -n`、`shellcheck -S error`、**立即 commit**（訊息以 `SA-051:` 開頭，註明是否已執行過），然後在新沙盒執行，確認 AC-051-02 與 AC-051-11 能跑完，再做 5～10。
- 之後每完成一項就 commit，不要把未提交的改動留在主 tree。
