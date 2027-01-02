**Task ID:** SA-444
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** Medium
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-<n>`（`<wt>`，分支 `SA-444-swe-<n>`，從 main 建）

# 子行程標記 `CLAUDECODE`／`CLAUDE_CODE_CHILD_SESSION`，移除 `<claude-code-hint />` 行

依據 REQ-412（`94545f957`）FR-412-01、02、04；AC-412-01、02、04。詢問對話框屬 SA-445，不做。
路徑根 `<wt>/oh-my-moda/crates/oh-my-moda-*`；讀碼所得、未執行。

## 1. 環境變數

`config/src/env/subprocess.rs` 加 `mark_agent_child(&mut std::process::Command)`，兩個變數設為 `1`。**只在下表「要」的位置呼叫**，不放進 `remove_inherited_credentials`／`sensitive_command`（會擴及 git、MCP）。

| 子行程 | 位置 | 帶變數 |
|---|---|---|
| Bash 前景（含逾時移背景） | `agent/src/tool/bash.rs` 約 296-303 | 要（FR-412-01） |
| Bash `run_in_background` | `tool/bash/spawn_background.rs` 約 158-162 | 要 |
| 沙箱、systemd scope | `tool/sandbox.rs` 約 225、`sandbox/bwrap.rs`、`bash/memory_limit.rs` 約 31 | 要（外層 `Command` 設定即繼承） |
| command hook（全部事件、含外掛） | `hooks/src/hook/spawn.rs` 約 30、37 | 要 |
| Skill 內嵌命令、`/run`、子代理的 Bash | 走 `BashTool` | 要 |
| http hook | `hooks/src/http.rs` | 不適用（無子行程） |
| Skill 腳本（`env_clear`） | `agent/src/skills.rs` 約 281 | 問 sa／pm |
| stdio MCP | `mcp/src/connection.rs` 約 70 | 問 sa／pm |
| statusLine | `cli/src/statusline/exec.rs` 約 50 | 問 sa／pm |
| 外掛 `install` 命令 | `cli/src/commands/plugin/install.rs` 約 324 | 問 sa／pm |
| git、gh | `agent/src/repo_git.rs`、`code_review/git.rs`、`code_conventions/prompt.rs`、`cli/src/statusline/git_info.rs`、`config/src/local_rules/ignore.rs`、`plugin/install/git_install.rs` | 問 sa／pm |
| IDE、剪貼簿、瀏覽器、tmux、herdr、brew | `cli/src/ide.rs`、`copy_command/clipboard.rs`、`mcp/browser.rs`、`app.rs`、`instance.rs`、`commands/update.rs` | 問 sa／pm |
| 探測類（shell、rm_guard、bwrap、systemctl、taskkill） | `config/src/shell/probe.rs`、`rm_guard/install.rs`、`sandbox/availability.rs`、`memory_limit/linux.rs`、`proc_group.rs` | 問 sa／pm |
| ommd 自身（daemon、respawn、attach） | `cli/src/background/{daemon,respawn,attach}.rs` | 問 sa／pm |
| apiKeyHelper、headersHelper、LSP、PowerShell | 讀碼未找到實作 | 不在本單 |

「問 sa／pm」各列本單一律不改。子代理在 ommd 行程內執行。
`!` 命令：讀碼只找到輸入佇列分類（`input_queue.rs` 的 `Kind::Bang`），沒找到執行分支；日後實作時須走同一個 `pump` 與標記。

**設定覆寫：** 專案／local 層的 `env` 整段不生效（`settings_env/merge.rs`）；managed／`--settings`／使用者層可設。子行程的 `cmd.env` 在其後，固定蓋成 `1`。`blocked.rs`、`shell::REMOVED`、金鑰清除清單不必改。

## 2. 提示行移除

新檔 `config/src/plugin_hint.rs`（`lib.rs` 依字母序一行）：單行判定＋串流過濾器，兩處共用。
**判定：** 去前後空白（含 `\r`）後，以 `<claude-code-hint` 開頭且下一字元是空白或 `/`、以 `/>` 結尾、中間沒有其他 `>`；不看屬性。整行連換行移除。行中內嵌、同行有其他文字、只以 `\r` 分隔者保留。

- **接點 A（所有 Bash 輸出唯一的共同點）：`agent/src/tool/bash/pipes.rs` 的 `pump`（約 115 行）。** stdout、stderr 各持一個過濾器，在 `write_chunk` 之前過濾。涵蓋前景、背景輸出檔、移背景、逾時、非 0 結束、超限存檔與預覽，以及下游的模型、畫面、stream-json、會話紀錄、`PostToolUse`。**不要改在 `into_result` 或 agent loop**：背景輸出檔由模型用 Read 讀，不經過那裡。
- **接點 B（FR-412-04 hook 輸出）：`hooks/src/hook.rs` `run_hook_command`。** 在 `wait_output` 之後、解析 JSON 之前過濾 stdout 與 stderr。

**串流要求**
- 行可能跨 chunk：只有「前置空白＋`<claude-code-hint` 前綴仍可能成立」的行暫存，其他位元組立即送出。
- 暫存上限 64 KiB，超過視為一般文字，該行其餘直接通過。
- EOF 或讀取錯誤時，沒有換行的末行做同一判定後送出。
- 以位元組處理，非 UTF-8 不改動；`total` 與各門檻仍按原始位元組計。

**已知後果（寫進文件）：** `cat`／`grep` 檔案內容中的整行標籤也會移除（FR-412-02）；Read 工具不受影響。

## 3. 行數

`bash.rs` 409（`invoke` 89／100；baseline 有 `bash.rs` 測試項，不要在檔內加測試）、`pipes.rs` 255、`spawn_background.rs` 180、`hook.rs` 483（`run_hook_command` 91／100）、`hook/spawn.rs` 99、`subprocess.rs` 57。新邏輯放 `plugin_hint.rs`，baseline 不上修。

## 4. 測試（先寫，確認修正前失敗）

- 單元 `config/src/plugin_hint/tests.rs`：逐位元組切塊、CRLF、前置空白、`v="9"`、行中內嵌、同行兩標籤夾文字、超上限長行、EOF 無換行、非 UTF-8。
- 整合 `cli/tests/it/sa444_subprocess_marker.rs`（依字母序登記）：
  - AC-412-01：Bash 前景、背景、command hook 印出兩個變數。
  - AC-412-02：stderr 整行提示＋兩行一般文字；行中標籤保留（對照）。另測背景輸出檔、逾時、非 0 結束、超限存檔。
  - AC-412-04：`-p` 合格提示移除、不詢問、不安裝。
  - hook stdout 的提示行不進模型。
- 開發環境與 CI 可能已帶 `CLAUDECODE=1`：啟動 ommd 前一律 `env_remove` 兩個變數，否則修正前也會通過。
- 既有測試：`rg claude-code-hint` 零命中，未發現前提失效者。

## 限制與步驟

- 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-hooks -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit（`SA-444:`）。
- 本機不跑 `cargo test`／`cargo build`。commit 後：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa444_`（項數大於 0），另跑 `d116_`、`sa314_`。隔離 HOME、127.0.0.1 stub、假金鑰。
- 不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。
- `<wt>/docs/usage.md`（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/SA-444.md`。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認（lead）

1. 「問 sa／pm」各列：取本批不帶，另請 sa 對 CC 實測（REQ 實測只涵蓋 Bash 與 hook；Skill 腳本與 stdio MCP 優先）。
2. 使用者層／managed 的 `env` 能否覆寫兩個變數：取固定 `1`（REQ 未規定、CC 未測）。
3. 「中間沒有其他 `>`」與 64 KiB 上限是 triage 提的；行首有 BOM 或 ANSI 色碼時會保留該行。
4. FR-412-04 只過濾 command hook 的原始 stdout／stderr；JSON 欄位（`additionalContext`、`updatedToolOutput`）與 http hook 回應內的提示不處理，需 sa 定義。
5. `docs/usage.md` 約 989 行提到「`!` 命令」，但找不到執行分支，請確認是否另有缺口。

## Reply

### Lead 定案與派工（2027-01-01）

**執行者：swe-20262796**。`<wt>`＝`/home/ubuntu/Workspace/oh-my-moda-wt/SA-444-swe-20262796`（分支 `SA-444-swe-20262796`，從 main 分出）。

1. 「問 sa／pm」各列本批不帶變數；sa 補測後有不同再另立。
2. 固定設為 `1`，設定的 `env` 不能覆寫。
3. 判定規則與 64 KiB 上限採用。
4. 只過濾 command hook 的原始 stdout、stderr。JSON 欄位與 http hook 不處理，寫進筆記的已知限制。
5. `!` 命令的執行位置由 lead 另查，不影響本單；若你發現它走 `BashTool`，補一項測試即可。

`bash/pipes.rs`、`spawn_background.rs`、`hook.rs` 與 D-188 第 2 張、D-405 C2、D-429 可能相鄰，後合入者解衝突。送審時註明哪些測試還沒有結果。

### 範圍更正（PM 裁決，2027-01-01；依 REQ-412 末節實測 `011eb6c85`）

環境變數表改為下列，取代定案第 1 點；提示行移除範圍不變：

| 子行程 | `CLAUDECODE=1` | `CLAUDE_CODE_CHILD_SESSION=1` |
|---|---|---|
| Bash（前景、背景、沙箱、scope）、command hook | 是 | 是 |
| 技能內嵌命令 | 是 | 是 |
| statusLine（`cli/src/statusline/exec.rs` 約 50） | 是 | 是 |
| stdio MCP（`mcp/src/connection.rs` 約 70） | 是 | 否 |
| `!` 命令 | 由 SA-350 做，本單不做 | 同左 |
| git 與表中其他各列 | 否 | 否 |

- stdio MCP 要能只設一個變數，請把設定函式拆成兩種，不要在呼叫端寫字串。
- 伺服器設定自己的 `env` 也寫了 `CLAUDECODE` 時，CC 沒測；取固定 `1`，寫進筆記。
- 測試補 statusLine 兩個變數、stdio MCP 只有一個、git 都沒有（對照）。

### 更正（sa 實測 `fcee07b3e`，2027-01-01）：MCP 伺服器自己的 `env` 優先

stdio MCP 伺服器設定的 `env` 若寫了 `CLAUDECODE`，伺服器看到的是設定值，取代先前「取固定 `1`」。做法：先設標記，再套用伺服器的 `env`。加一項測試，對照為沒有寫時得到 `1`。Bash、hook、statusLine 仍固定為 `1`。

### swe-20262796（2027-01-01）：送審

- `db3954b3c`：範圍照兩次更正（statusLine、技能內嵌命令兩個變數；stdio MCP 只有 `CLAUDECODE`，伺服器 `env` 優先；git 不帶）。check 與 module_lint 通過。
- 測試：`cli/tests/it/sa444_subprocess_marker.rs`、`config/src/plugin_hint/tests.rs`。
- **尚無任何實跑結果**：`sa444_`、`d116_`、`sa314_`、config `--lib sa444_` 背景執行中；修正前的失敗結果尚未跑。
- 已知限制寫在 `docs/notes/swe/SA-444.md`：讀取 task 被中止時，暫存中的未完行（只有空白或像提示的前綴）不會寫出。

### Lead 審查 db3954b3c（2027-01-01）：通過，補一項測試後放行

標記與過濾的位置、覆寫順序、門檻仍按原始位元組計，都符合條文；已知限制接受。

**補一個 commit（只加測試，不必再審）：** 沙箱內的 Bash 也要有兩個變數（派工單表格列出、目前沒有測試）。`sandbox.enabled: true`，命令印出 `CLAUDECODE` 與 `CLAUDE_CODE_CHILD_SESSION`，期望 `1/1`；另斷言該命令真的在沙箱內執行（沿用既有沙箱測試的判定與 bwrap 略過方式）。

commit 後先停掉這個 worktree 裡你自己的測試，再以 Bash 背景執行 `bash /tmp/lead-pr3/restart.sh sa444 d095`。執行期間不要動這兩個 worktree。

### Lead 審查 D-095 診斷 f084c7d77（2027-01-01）：通過

共用的 `finish` 合併了兩段重複程式，斷言只變嚴。單獨開 PR，下次偶發失敗時就有完整紀錄；根因仍未定，D-095 不因此結案。

### swe-20262796（2027-01-01）：修正前結果

`db3954b3c~1` 套上本單測試：`sa444_` 1 passed（git 對照）、8 failed（run 53024034407）。

### lead 稽核（2027-01-01）

未結。放行腳本 `oh-my-moda-hooks` 測試失敗（log `/tmp/lead-pr3/sa444/test-oh-my-moda-hooks.log`），無 PR。下一步（lead）：讀失敗訊息後派修。

更正與現況（2027-01-01）：最後一次放行 `hooks` 已通過（253 項），失敗的是 `cli sa444_`（run 53050138883）：`sa444_hint_lines_are_removed_when_the_command_fails_or_times_out`（`sa444_subprocess_marker.rs:56`）、`sa444_hint_lines_are_removed_from_background_and_saved_output`。

待派 swe（名額空出即派）：沿用 `SA-444-swe-20262796` worktree，併 main、修到通過後 `task_pr.py open SA-444`。

**Done：** 已派 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-444-swe-20262987.md`。
