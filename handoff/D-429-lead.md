# D-429（High，安全）：沙箱沒有保護存放 MCP 伺服器的 `~/.claude.json`

- **Task ID**：D-429
- **執行者：swe-20262792**，優先於 D-426
- **Worktree**（以下簡稱 `<wt>`）：`/home/ubuntu/Workspace/oh-my-moda-wt/D-429-swe-20262792`，分支 `D-429-swe-20262792`，從 main 分出

## 問題（讀碼確認，未重現）

家目錄在沙箱內可寫時（例如 `sandbox.filesystem.allowWrite` 列出 `~/`），沙箱內的命令可以改寫 `~/.claude.json`，加入 user 範圍的 MCP 伺服器。下次啟動 `ommd` 時，該伺服器會在沙箱外執行。

`oh-my-moda/crates/oh-my-moda-agent/src/tool/sandbox/policy.rs` 的 `protected()` 已保護性質相同的 `~/.ommd.json`，漏了這個檔。

## 做法

1. 加入 `~/.claude.json`，以及仍會讀取的舊檔 `~/.claude/mcp.json`。
2. 核對 `ommd` 讀取 MCP 伺服器、hook、外掛與核准紀錄的所有使用者層檔案，逐一列出是否受保護，寫進 Reply。還有其他遺漏時先回報，不自行擴大。
3. 檔案不存在時沿用現行佔位機制。命令結束後佔位檔必須清除，不可留下空的 `~/.claude.json`。
4. 列出主機端改寫這兩個檔的地方（`mcp add`／`remove`、`purge` 等）。以改名方式寫入會讓執行中命令的保護失效，屬 D-375 的範圍：`mcp` 已由 D-375 處理，其他只列出，不在本單改。

## 必過測試

放 `oh-my-moda/crates/oh-my-moda-cli/tests/it/d429_user_mcp_config.rs`，依字母序登記 `main.rs`。先取得修正前的失敗結果；重現不了就停下回報。

| 情境（沙箱啟用、`allowWrite` 含 `~/`） | 斷言 |
|---|---|
| 沙箱命令改寫既有的 `~/.claude.json` | 內容不變，命令得到錯誤 |
| 檔案原本不存在，沙箱命令嘗試建立 | 命令結束後檔案不存在 |
| 舊檔 `~/.claude/mcp.json`，既有與不存在 | 同上 |
| 對照：同一個命令寫 `~/plain.txt` | 成功 |
| 對照：沙箱外的 `ommd mcp add --scope user` | 照常寫入 |

寫入的那一行放進專案內的腳本，做法同 D-375 的 `tamper_script`；路徑出現在命令字串時會要求核准，命令不會啟動。測試要確認 `bwrap` 真的有執行，不是略過。

## 步驟與限制

- 測試一律用隔離 HOME 與暫存目錄，先斷言目標在暫存目錄內；不碰真實的 `~/.claude.json`、`~/.claude`，不改 sysctl、AppArmor。
- commit 前在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-429:` 開頭，只加明確檔案。
- 本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d429_`，項數要大於 0。
- `<wt>/docs/usage.md` 的沙箱保護清單補上這兩個檔（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/D-429.md`。不改 `docs/changelog.md`。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`。
- hash 與實際輸出寫進 Reply 之後（`###` 標題），註明哪些測試還沒有結果，通知 lead，停下等審查。

## Reply

**Done：**（lead 2027-01-01）PR #1172 review PASS、CI 通過，等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1172-review.md`。以下為先前紀錄。

### Lead 看過重現測試 `cfa4cad9e`（2027-01-01）：補一處

`tamper(".claude/mcp.json", false)` 沒有先建立 `~/.claude`。目錄不存在時 shell 本來就寫不進去，修正前也會通過，證明不了保護有效。不論 `existing`，都先建立上層目錄；另外加一個 `~/.claude` 也不存在、腳本先 `mkdir -p` 再寫的案例，命令結束後不可留下 `mcp.json`。

其餘寫法正確。不必停下，直接接著做修正，完成後一起送審。

### 範圍更新（PM 裁決、sa 實測 a048c26bf，2027-01-01）

- 三個 MCP 設定檔在任何 `allowWrite` 之下都唯讀，明確列出該檔也一樣：`~/.claude.json`、`~/.claude/mcp.json`、`~/.ommd.json`。
- 改寫、建立、改名（含以其他檔案改名覆蓋）都要擋；CC 實測連改名也擋。測試補 `~/.ommd.json`、改名，以及 `allowWrite` 明確列出該檔的案例。
- 依據：REQ-073 末節。`~/.claude/.mcp.json` 不在範圍（CC 不讀它）。
- shell 啟動檔（`~/.bashrc`、`~/.profile` 等）另案 D-431，本單不做。

### Lead 審查 2dd24821f（2027-01-01）：產品程式通過，測試待補

- 加入 `protected()` 即對三個檔在任何 `allowWrite` 下生效（唯讀優先於可寫範圍），做法正確。
- 剩下測試：上兩節列的案例（先建立 `~/.claude`、`~/.claude` 不存在時先 `mkdir -p`、`~/.ommd.json`、改名與改名覆蓋、`allowWrite` 明確列出該檔）。
- `purge` 以改名寫入 `~/.claude.json` 會讓執行中命令的保護失效：本單不改，記在筆記即可，由 lead 另行登錄。

### swe-20262792：實作完成（修正前、修正後的測試都還沒有結果）

- commit：`cfa4cad9e`（重現測試）、`2dd24821f`（修正）、`b3110c3c0`（測試照補充與範圍更新改寫）。check（agent、cli）exit 0、`MODULE-LINT OK 1667`。
- 修正前驗證用分支 `D-429-red` 的 `fffcd9390`＝`cfa4cad9e` 加新版測試檔（不含修正）。
- 產品改動一行：`protected()` 加 `~/.claude.json`、`~/.claude/mcp.json`。明列該檔的 `allowWrite` 與改名由既有掛載順序與掛載點擋下，是否成立以測試結果為準。

**使用者層檔案清單（讀碼）**

| 檔案 | 沙箱內保護 |
|---|---|
| `~/.claude.json`、`~/.claude/mcp.json`（本單）、`~/.ommd.json` | 唯讀，不存在時也佔位 |
| `~/.ommd/settings.{json,yaml,yml}`、`~/.claude/settings.{json,yaml,yml}` | 唯讀，不存在時也佔位 |
| `~/.config/ommd/trusted-folders` | 唯讀，不存在時也佔位 |
| `~/.claude/agents`、`commands`、`skills`、`~/.ommd`、`~/.moda` | 家目錄在可寫清單內且**已存在**才保護 |

**另發現的缺口（未改，請裁決）**

1. `~/.claude/agents`（子代理定義可帶 hooks、mcpServers）、`~/.claude/skills`、`~/.ommd`（含 `plugins/registry.json`）原本不存在時，沙箱命令可以建立。
2. `~/.config/ommd/remote-authorized-keys`、`~/.claude/mcp-credentials.json` 列在隱藏清單，隱藏對不存在的路徑不佔位（`mounts.rs` `Kind::Hidden`），家目錄可寫時可以建立；前者等於自行加入遠端控制金鑰。
3. `~/.claude/output-styles`、`~/.claude/rules`、`~/.claude/AGENTS.md`、`keybindings.json` 不在清單（影響提示或按鍵，不直接執行程式）。

**主機端改寫**：`mcp add`／`add-json`／`remove`（`entry_edit`，屬 D-375）；`purge`（`purge/claude_json.rs`，改名寫入，會讓執行中命令的保護失效，本單未改）。

### swe-20262792：待補案例已在 `b3110c3c0`

| 案例 | `d429_user_mcp_config.rs` |
|---|---|
| 先建立 `~/.claude` | 除 `MKDIR_WRITE` 外一律先建立上層目錄 |
| `~/.claude` 不存在、先 `mkdir -p` | `tamper(".claude/mcp.json", false, MKDIR_WRITE, ..)` |
| `~/.ommd.json` | `d429_ommd_json_is_read_only_under_any_allow_write` |
| 改名、改名覆蓋 | `RENAME_AWAY`、`RENAME_OVER` |
| `allowWrite` 明列該檔 | `matrix()` 的 `["~/", "~/<檔>"]` 與只明列該檔 |

`purge` 改名寫入已記在 `docs/notes/swe/D-429.md`。HEAD `b3110c3c0`，工作區乾淨；測試結果仍未出。

### Lead 審查 b3110c3c0（2027-01-01）：通過

- 放行腳本：`bash /tmp/lead-pr3/restart.sh d429`，以 Bash 背景執行。
- 另發現的缺口都成立，本單不加：由 lead 請 pm 另行登錄（不存在的 `remote-authorized-keys`、憑證檔、`~/.claude/agents` 與 `skills`、`~/.ommd`）。
