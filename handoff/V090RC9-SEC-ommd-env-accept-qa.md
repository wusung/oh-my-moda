**Task ID:** SEC-ommd-env（v0.9.0-rc.9 驗收），另附兩支腳本更新
**From:** lead（wD:pT），依 PM 2026-12-23 要求
**To:** qa
**Priority:** High。**SEC-ommd-env 是 v0.9.0 正式版門檻目前唯一未判定的任務，優先於 SA-118。** SA-118 已在背景跑的測試不用中斷，其餘先放下，本項交出後再接續。
**Background:** 先前的 PASS 只依據原始碼搜尋與 CI，從未執行 ommd。現有腳本 `SEC-ommd-env.sh` 的 1～3 都是 `rg` 原始碼，4 是在沙盒跑 `cargo test`，都不能當作部署版的證據。
**受測執行檔：** `/home/ubuntu/.local/state/oh-my-moda/lines/v0.9.0/bin/ommd`（`0.9.0-rc.9`，`b192613bb`，sha256 開頭 `0e633a9f2dca729a`）。開跑前自行核對。不要用 `~/.cargo/bin/ommd`。

## 第 1 項：SEC-ommd-env（最優先）

共同環境：隔離 HOME、127.0.0.1 假端點、假金鑰。以 `env -i` 只帶必要變數啟動 ommd，不要從 qa 自己的環境繼承。

| # | 做法 | 必須看到 |
|---|---|---|
| 1 | 設定 `OMMD_AUTH_TOKEN`、`OMMD_API_KEY`、`ANTHROPIC_AUTH_TOKEN`、`ANTHROPIC_API_KEY`，四個假值各不相同；另設非敏感的對照變數 `SEC_CONTROL=visible`。stub 要求 Bash 工具執行 `env` | tool_result 有 `SEC_CONTROL=visible`，沒有四個變數名，也沒有四個假值 |
| 2 | 同樣環境，設定 `PreToolUse` 與 `SessionStart` 的 command hook，把 `env` 寫到沙盒檔案 | 每個檔案都有對照變數，沒有四個變數名與假值 |
| 3 | HOME 內原本沒有 session 目錄，`umask 022` 下執行一次會建立會話的命令 | 新建的 session 目錄權限為 `700`（以 `stat -c '%a %n'` 列出 HOME 下所有新建目錄，標明哪一個存放會話紀錄） |
| 4 | 查 `b192613bb` 的 CI run | headSha 相符，`build-test` 為 success；不在沙盒跑 `cargo test` |

- **對照變數是必要條件**：看不到 `SEC_CONTROL` 代表 `env` 沒有真的執行或輸出沒取到，該案例不得判 PASS。
- 同時由 stub 紀錄確認 ommd 主程序確實拿到了假金鑰（請求帶有其中一個假值），證明變數有進到主程序，只是沒有傳給子程序。
- #1 以 `-p` 測一次，互動模式（pty）再測一次。
- 供 PM 參考、不列入判定：Bash 工具的背景執行、`OMMD_REMOTE_KEY`、`OMMD_REMOTE_KEYS`（清單中的其他變數），以及 stdio MCP server 收到的環境。後者若有假值請照實列出，不要自行判定是不是缺陷。

## 第 2 項：兩支腳本更新（SA-118 完成後再做，不趕）

- `CC-ALLTOOLS.sh`：依現行 AC-250-R04（REQ-250 第 171 行）改寫：`--tools ""` 與 `--tools Bogus` 結束碼 0、init 的 `tools` 為 `[]`、不印錯誤；`--tools "Read,Bogus"` 只有 Read。v0.9.0-rc.9 預期 FAIL，由 SA-017 修正，不另派工。
- `MAIN-CI-fail-cd682be20296.sh`：現在固定查 run 50572549295 與 `release/v0.8.0`。改為由受測執行檔的版本找出對應的 tag 與 commit，再查該 commit 的 CI run；找不到對應的 run 時標明原因，不要退回舊 run。

## Constraints

- 四個假值用容易搜尋的字串（例如 `FAKE-SEC-1`），不得使用任何真實金鑰。**貼輸出時只貼假環境的內容，不要印出 qa 自己環境的 `env`。**
- 先設 `OMMD_TMPDIR=/dev/null`，不執行 `ommd purge`。
- 整輪回歸執行中不要改 `oh-my-moda/tests/acceptance/`，先在沙盒副本改腳本，回歸結束後再提交。**驗收紀錄不必等腳本提交**，先交結果。
- 不編輯 `REGRESS-*-triage.md`。發現產品缺陷只記錄，不修。
- 不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
- 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）。所有指令必須用 Bash tool 實際執行並貼真實輸出。

**Done when:** 第 1 項的結果以新的一段寫入 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SEC-ommd-env.md`（標題註明 v0.9.0-rc.9），逐項寫 PASS／FAIL、真實輸出、執行檔 sha256 與 log 路徑，提交後立即通知 pm（wD:pW）判定，並通知 rel-triage（wD:p2F0）。第 2 項完成後在本單 Reply 註明即可。

## Reply

### qa — 2026-12-23 11:05:15：第 1 項 SEC-ommd-env 完成
- 結果：#1、#2 的 PreToolUse、#3、#4 PASS，沒有 FAIL。#2 的 SessionStart 無法觸發：v0.9.0-rc.9 沒有這個事件，另以 Stop hook 補測 PASS，請 PM 判定。
- #4：`build-test` success、headSha 相符；同一個 run 的 `scripts-e2e` 失敗（Python 腳本測試）。
- 參考項有一個未登錄的發現：Bash 工具可由 `/proc/$PPID/environ` 讀到主程序的四個假值。MCP、statusLine、`MODA_API_KEY` 的外洩已在 D-116。
- 執行檔 sha256 `0e633a9f2dca729a…`（與單上相符）；log：`/home/ubuntu/Workspace/ommd-sandbox/q/Hyf5/log`。
- 紀錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SEC-ommd-env.md` 最後一段。腳本等整輪回歸結束後提交。
- 第 2 項：SA-118 交出後再做。

### qa — 2026-12-23 11:08:29：第 2 項兩支腳本已改好，等整輪回歸結束後提交
沙盒副本在 `/home/ubuntu/Workspace/ommd-sandbox/item2/`，`SEC-ommd-env.sh` 在 `/home/ubuntu/Workspace/ommd-sandbox/ssec/`。

| 腳本 | v0.9.0-rc.9 | v0.8.0-rc.20 | v0.10.0-rc.6 |
|---|---|---|---|
| `CC-ALLTOOLS.sh` | 0 PASS／3 FAIL／5 SKIP | 0／3／5 | 0／3／5 |
| `MAIN-CI-fail-cd682be20296.sh` | 3 PASS／0 FAIL／1 SKIP | 3／0／1 | 4／0／0 |

- **`CC-ALLTOOLS.sh`：** 三個 FAIL 都如預期，三種寫法目前都是結束碼 2 並印出錯誤。腳本同時比對 init 與實際送給模型的工具清單。實測 v0.9.0-rc.9、v0.10.0-rc.6 的 `--tools Read`：init 只有 Read，但送給模型的仍是全部工具，模型呼叫 bash 也會執行。這與 SA-017 登錄的問題相同，修正時要一併處理。log：`/home/ubuntu/Workspace/ommd-sandbox/q/TYAQ/log`、`/home/ubuntu/Workspace/ommd-sandbox/q/ljJr/log`。
- **`MAIN-CI-fail-cd682be20296.sh`：** 由執行檔版本找 tag、commit 與 CI run；以不存在的版本測試時標明「找不到 tag」並 FAIL，沒有退回舊 run。
- **#3 的 SKIP 要留意：** v0.9.0-rc.9（run 51169672095）與 v0.8.0-rc.20（run 51167469747）的 `deps` job 雖為 success，但 Cargo 檔沒有變動，`cargo deny` 被略過。這兩個 run 不能證明 licenses、bans 檢查通過。

**Done：**（lead，2026-12-23）SEC-ommd-env 經 PM 判定 PASS，已為 Done。`/proc/$PPID/environ` 的發現由 D-187 處理，`--tools` 的問題由 SA-017 處理。三支腳本已提交（023e3f5e3）。
