**Task ID:** SPEC-next2-20261231
**From:** lead（wD:pT）
**To:** triage（wD:pF8）

# 下一批派工規格

SPEC-next 全部採用。SA-050 的盤點找出四個原設計會漏的點，單已依它重寫：`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-050-batch2-lead.md`。

## 依序處理（格式同上一批）

1. **複核 SA-050 的單**：對照你的清單，看三個 commit 的分法與裁決有沒有遺漏或互相矛盾。只列問題，不改單。
2. **SA-050 第 3 批**（REQ-050 FR-050-09、10，AC-050-10、11）：檔案工具的範圍限制與保護路徑。列出所有檔案工具與會讀寫檔案的入口，特別是連結解析、`@檔案`、圖片與 PDF 讀取、存檔的工具輸出。
3. **D-353**（Stop hook 警告印兩次）與 **D-345**（REQ-035 FR-035-10、AC-035-21）：各一張小單。
4. **SA-132、SA-136**：SA-116 合入後可派，請以分支 `SA-116-swe-20262790` 為底核對。
5. **SA-361** 的規格；另寫 SA-220 與 SA-301 誰先做，附理由。
6. **D-338**（Edit、Write 先讀後改；REQ-250 FR-250-02-01、03-04，`27fa45626`）：非 Claude 模型一律要求先讀。請特別查「已讀過」的紀錄要放哪裡、`--resume` 與壓縮後如何重建、Bash 讀檔視同讀過的判定可否沿用既有的命令分析，以及哪些既有測試會因此失敗。

## 限制

- 只讀碼與寫規格，不改程式，不跑 `cargo test`、`cargo build`；不執行 `ommd plugin uninstall`、`ommd purge`。
- 每完成一項就更新 Reply 並通知 lead。第 1 項請最先回覆，SA-050 是下一個要派的任務。

## Reply

Received（triage）。

### 插隊 1：SA-416 派工規格（REQ-402；一張 PR，產品約 150～200、測試 300～400 行，估；**可派，底分支 `main`**）

讀碼（`main` `6252278b9`，關鍵三點在 `995b04edc` 複核）；未執行。路徑省略 `oh-my-moda/crates/oh-my-moda-`。`agent/`、`config/`、`mcp/` 指各 crate `src/`。

**做法：** `McpServerTool` 實作 `loss()`（`always_ask: true`）與 `auto_ask()` 沿用既有機制。**只做這步仍有 4 個洞**（下表 ★）。

**權限入口清單**
| 入口 | 現況 | 要做 |
|---|---|---|
| 主迴圈、streaming、前景子代理、inline `mcpServers`、外掛 MCP（SA-384）、`-p` | 照一般規則執行 | 每次詢問／無回答者拒絕；`loss` 即涵蓋 |
| allow 規則、不再詢問、`bypassPermissions`、`acceptEdits`、PreToolUse `allow`、PermissionRequest `allow` | 放行 | `loss` 即涵蓋（`config/permission.rs:446-450`、`permission_request.rs:53-56`） |
| ★ **auto 分類器** | 可放行（`config/permission/auto_scope.rs:66`） | 必須實作 `auto_ask`（`loop_/tool_permission.rs:146,189`） |
| `--permission-prompts auto` | 放行 | `always_ask` 即擋（`tool_permission.rs:148`、`permission_request.rs:253`） |
| ★ **`--permission-prompt-tool` 回 `allow`** | 放行，`always_ask` 擋不住（`loop_/prompt_answer.rs:228-248` 無檢查） | 此處（兩條路徑唯一匯合點）對帶標記工具把 `Allow` 轉 `Deny`，訊息照 FR-402-06 |
| ★ **`dontAsk`＋PreToolUse `ask`** | 互動下會詢問（`config/permission.rs:440` 先於 `protected`） | 該 arm 排除 `DontAsk && AlwaysAsk`（函式近 100 行，寫在同一行） |
| ★ **執行時標記過期／自動重送** | 見下 | 送出前檢查 |
| prompt tool 本身帶標記（`agent/tool/mcp/mod.rs:199-209`，不過閘門） | 直接呼叫 | 以未核准送出前檢查擋下（裁決 O3） |
| deny 規則、hook deny、ask 規則、plan 拒絕 | | 不變、仍優先 |
| `Skill`、技能內嵌命令、`/run`、ReadMcpResource／McpEvents、slash／code review／`ommd mcp` | 不發 `tools/call` 或只跑 bash（rg） | 不改；`McpSession::call` 作最後防線 |
| 背景子代理 | 未發現背景執行路徑（只做 rg） | 無法詢問即拒絕 |
| stream-json `can_use_tool`（`cli/src/stream_input.rs:227-240` 未實作）、remote control（`remote_control/host_tools.rs:19` 無 MCP） | 不可達 | 不改 |
| 本機核准者（`loop_/tool_call.rs:58`） | 使用者本人 | 保留 |

**能否沿用：** 可以，需 `Loss.always_ask=true`（只改 `ToolClass` 不夠）。套用後只剩互動使用者與本機核准者能核准（加上述 ★ 修正後）。「不再詢問」不會出現（`loop_/offers.rs:80-102`），以 PTY 測試確認。

**標記傳遞：** `mcp/paging.rs`（原樣保留）→ `agent/tool/mcp/catalog.rs` `set_server` → `McpServerTool` → `loss` → `classify`。取值用 `def.get("_meta")?.get("anthropic/requiresUserInteraction")`（鍵含 `/`，不可用 JSON pointer）；同名多筆任一帶標記即算。**`loss` 要讀即時 catalog**，不讀 `self.tool.definition`（子代理工具是舊快照）。
**重新列出與競態**
- `McpSession::call` 加 `approved` 參數，送出前 `refresh`；帶標記且未核准回錯，下次就會詢問。`McpServerTool` 必須覆寫 `invoke_approved`。
- refresh 加 `tokio::sync::Mutex`（`take_tools_changed` 先清旗標再 await）。
- `mcp/client.rs:114-132` header mismatch 重送前檢查。
- HTTP session 404／重連後原樣重送（`mcp/http.rs:307-312`）：裁決 O2。
- 重列失敗保留舊清單。

**檔案：** 新 `agent/tool/mcp/interaction.rs`；`tool/mcp/{server_tool,mod,catalog}.rs`、`loop_/prompt_answer.rs`、`config/permission.rs`、`mcp/client.rs`、`docs/usage.md`。無 baseline 項。
**衝突：** 與 D-346 無同檔（不改 `permission_request.rs`、`tool_permission.rs`、`skill_call.rs`），合入順序不拘，後合者加跑「auto＋PermissionRequest allow → 拒絕」。SA-384 只同 `tool/mcp/mod.rs` 一行。
**測試：** `cli/tests/it/sa416_mcp_user_interaction.rs`（`main.rs` 在 `sa403_version_gate` 後）；stub 擴充 `tests/fixtures/sa305_mcp_server.py`（`STUB_INTERACTION`、呼叫後加標記並送 `list_changed`）。每項附未標記對照：AC-402-01～05、auto（無分類器請求）、`--permission-prompts auto`、PermissionRequest allow、dontAsk＋ask（PTY）、ask＋prompt tool allow、子代理與 inline、同一批中途加標記、prompt tool 本身帶標記。

**裁決（建議值）：** O1 FR-402-07 無 `can_use_tool` 可承載，列不適用、另記缺口（pm）；O2 重連後未核准的 `tools/call` 不重送，本單修掉（lead）；O3 prompt tool 本身帶標記拒絕（pm）；O4 本機主控台核准視為人工（pm）。

### 插隊 2：SA-415 派工規格（REQ-401；一張 PR，產品約 250～350、測試約 400 行，估；**可派**）

只讀碼，未執行。路徑省略 `oh-my-moda/crates/oh-my-moda-`。
**底分支：** `main`。建議 D-346（`3d1c1fbcc`，未合入）先合再開（同改 `loop_/skill_call.rs`）；D-346 若遲未合，不要為此卡住，解衝突只有該檔。與 SA-416 產品檔不重疊（416 只改 `prompt_answer.rs`、`permission.rs` 與 MCP），只撞 `tests/it/main.rs`，可並行。

**做法：** 新檔 `config/src/permission_rules/param.rs`：解析（第一個 `:` 切開、兩側 trim）、欄位表、`restrict(base, deny, ask, tool, args)`。順序：參數 deny ＞ 原 deny ＞ 參數 ask／原 ask ＞ 原 allow／Unmatched。只加嚴，`allow` 不進新邏輯。

**權限入口清單**
| 入口 | 位置 | 要做 |
|---|---|---|
| 一般工具、檔案工具、Bash（含主對話串流／非串流、前景子代理、技能內嵌命令、stream-json、remote control、auto、bypass／dontAsk／plan） | `agent/src/loop_/rule_decision.rs:19` `evaluate` | 函式出口套 `restrict`；這些路徑都經同一 gate，只需測試 |
| Bash 樣式 | `config/src/permission_rules/bash.rs` `patterns()` | 非 `:*` 的參數規則不當命令樣式 |
| 沙箱外執行 | `loop_/unsandboxed_gate.rs:11-45` | 字串全等改用 `param` 解析（冒號旁有空白就失效） |
| Skill | `config/src/skill_rules.rs:23`、`loop_/skill_call.rs:31,90` | 加原始 input 比對，在自動放行（`:35`）之前 |
| MCP | `config/src/permission_rules/mcp.rs:77-93` | 參數比對放 matcher（session、代理規則不經 `partition_rules`）；server 層與萬用字元寫法略過 |
| **最終參數重驗（缺口）** | `loop_/file_gate.rs:83` `check_before_run` | prompt tool、本機核准者改寫或 `merge_global_args` 後，現在只重驗檔案 deny 與 worktree。要對最終 args 重驗全部工具的參數 deny（含 MCP、Skill） |
| hook `updatedInput`（PreToolUse、PermissionRequest） | `prepared_gate`、`permission_request.rs` | 經上兩列涵蓋，測試 |
| **代理定義 `disallowedTools`（缺口）** | `agent/src/subagent/tool_filter.rs`、`cli/src/session_agent.rs:109`、`subagent/mcp_run.rs:70` | 參數項現在被當工具名、靜默無效。併入子代理 `permissions.deny`，要在 `new_subagent` 之前（巢狀才拿得到）；`--agent` 主會話同 |
| `--disallowedTools`／settings 同名鍵 | `config/src/tool_rules.rs` | 已併入 deny，不改 |
| 規則驗證、`/permissions` | `config/src/permission_rules.rs:318` `check_rule_in` | 主要欄位（`command`、`file_path`、`path`、`url`…）與 MCP 無效寫法回 Err 並建議語法；有效參數規則要在 `inert_reason` **之前**返回 |
| 路徑規則 | `path_rules/parse.rs:77`、`advice.rs:61` | 參數規則回 `Form::Inert`、不警告 |
| **`ommd doctor`（缺口）** | `cli/src/commands/doctor.rs:73` | 列出 `report.issues`（FR-06） |
| hook `if`、`@` 提及、CLAUDE.md import | | 不適用 |
| 直接 `invoke` 的 slash command（`slash_commands.rs:557` `/run`） | | 是否受權限管制未查；D-354 會移除其執行 |

**CC → ommd 欄位：** `Agent`／`Task` 的 `model`、`subagent_type`、`isolation`、`effort` 同名；比模型送出（經 hook 改寫、正規化）的值，省略不中、不展開別名。`Bash` `run_in_background`、`timeout`、`dangerouslyDisableSandbox` 同名；`command` 是主要欄位（忽略並警告）。`Read`／`Edit`／`Write` 主要欄位是 `path`（`file_path` 亦忽略並警告）。`WebFetch(url:…)` 警告改用 `domain:`。`Skill` 的 `skill`、`args` 比原值。`mcp__*` 任意參數、不分大小寫。要加測試核對欄位表涵蓋各工具 `input_schema`。

**判定不出值（NFR-01）：** 欄位沒送、內建工具 null → 不中。內建工具物件／陣列，MCP 物件、巢狀、null → **deny／ask 視為命中**。MCP 純量陣列任一元素相符即中。字串、數字、布林轉字串比。

**既有語法不變**
判斷順序：`mcp__*` 走 MCP 規則 → 冒號前是該工具輸入欄位才是參數規則 → 其他走舊語法。
**撞名：** `Bash(timeout:*)`、`Bash(command:*)` 是合法前綴寫法，照 FR-04 字面做會**放寬既有 deny**。建議內容為 `單字:*` 時保留前綴語意（`timeout` 同時做參數比對取聯集）。
**對照測試（deny、ask）：** `git:*`、`npm run:*`（不中 `npm install`）、`timeout:*`、`command:*`、`WebFetch(domain:…)` 含萬用字元與網址解析失敗、`Read`／`Edit`／`Write` 路徑與 `!` 排除、`Agent(型別)` 與 `plugin:name`、`Skill(name)`、`Skill(plugin:*)`、`mcp__s`、`mcp__s__t`、`mcp__s__*`、`mcp__*`、`mcp__s(*)`、`SandboxNetworkAccess(domain:x:443)`、`loop_/mcp_permission.rs` 既有 `repo:acme*`。

**限制與測試：** `permission_rules.rs` 715 行，邏輯放 `param.rs`；`agent.rs` 798／800，只加一行，輔助放 `subagent/param_deny.rs`。`cli/tests/it/sa415_param_rules.rs`：AC-401-01～06 各附拿掉規則的對照、三條 `updatedInput` 改寫、代理定義與 `--agent`、`--disallowedTools`、doctor、子代理內。`Agent` 的 ask 在 bypass `-p` 下確實拒絕（讀碼推定，未驗）。

**裁決（建議值）**
- pm：撞名取聯集；內建非純量 deny／ask 視為命中；FR-06 使現有 `mcp__s__*(p:v)` 類 deny 失效（放寬），照 REQ 並警告、寫 changelog。
- lead：`Agent(...)` 暫不涵蓋 `create_subagent`。
- **另開單（lead／pm）：** prompt tool 改寫後，非參數的 deny（Bash 命令、`Skill(x)`、MCP）也沒重驗（`check_before_run`），本單只補參數 deny；scratchpad 讀寫會蓋過 ask（`scratchpad.rs:232`，既有）。
- 文件寫明：參數名打錯仍靜默無效（落到舊語法）。

### 第三輪（main `b04b93ca2`；全部只讀碼，行數為估計；路徑省略 `oh-my-moda/crates/oh-my-moda-`）

#### 三-1 SA-426 `/continue`（XS，**可派；不併入 D-341 的 PR**）
不併的理由：一任務一張 PR（`lifecycle.md:79`），且兩者沒有共用產品檔。可交同一位 swe。
改：`agent/src/slash_commands/registry/unsupported.rs:24` **刪掉 `"/continue"`**（否則「兩表不得重疊」測試失敗）；`registry.rs` 在 `/context`、`/copy` 間加 `cmd("/continue", Unavailable)`；`registry/tests.rs:78-86`；`tool/skill/cli_commands.rs` `BUILTIN`；`cli/src/interactive/session_switch.rs:66`；`cli/src/input_queue.rs:26-27` `LEAVES_SESSION`；`docs/usage.md`。語意是 `/resume` 別名，不是 `--continue`。測試：`/continue <id>`、無參數開選單、`-p` 與 `/resume` 相同。#1108 也改 `input_queue.rs`（看到的 hunk 不重疊，其他未核對）。

#### 三-2 SA-350＋D-354（L，900～1300 行含測試；**等 SA-396 合入**）
`/run` 已裁決（FR-313-20）：名稱保留、不執行。兩者同一 PR。
**順序：** SA-396（正在改所有要接的輸入檔）→ SA-357（改 Enter／換行區分，貼上判定建在其上；lead 定）→ **SA-350 批 1＋D-354** → SA-304 → SA-098。#1108（`input_queue.rs`）、#1115（`interactive/queued.rs` 已有 `!` 分支）先合。
**要點**
- **來源判定（安全核心）：** 只有 TTY 固定底部區的鍵盤路徑能把輸入標為 shell；不得在 `handle_input_line` 用開頭 `!` 判斷（初始 prompt 同路）。遠端、`-p`、管線、排程、技能一律不標。
- 貼上判定（FR-313-18，lead 門檻寫進單）：記時間戳於 `bar_input.rs:295` 與回合中監看端；預打字元沒有時間資訊，一律留草稿。
- 詢問中（FR-313-19）：核准選單、網路同意、#1106 提問卡片都要保留 `!` 草稿。
- **工作中送出：** `input_queue::absorb`（`Kind::Bang`，`:71-77`）現在會送給模型，本批要改成不排入。
- 執行器新檔 `agent/src/user_shell.rs`：`tool/sandbox.rs:225`、`tool/bash/proc_group.rs:66`；**不可用 `BashTool::invoke`**（30 秒時限）。不套權限、deny、hook、沙箱。即時輸出與 stdout／stderr 交錯順序要補介面。
- 結果以 `bash-input`／`bash-stdout`／`bash-stderr` 標籤入對話、內容要跳脫；觸發回應必須 `expand_mentions=false`，否則輸出中的 `@路徑` 會夾帶檔案。
- D-354：刪 `handle_run`（`slash_commands.rs:549`），**保留** `"/run"` 分派臂（回固定說明）與 registry；只刪分派臂會改去執行名為 `run` 的使用者技能。
- 上限：`agent.rs` 798、`slash_commands.rs` 776 不可加碼。
- 測試 `cli/tests/it/sa350_*.rs`（`tests/it/common/pty.rs`）；打字逐字送或 Enter 前等 500 ms 以上。
**裁決：** pm／lead：FR-313-03（`!` 歷史）依賴 SA-397，建議移出批 1。lead：SA-357 是否一定在前（代價是 `/run` 晚移除，目前只剩本機互動路徑）。

#### 三-3 SA-304 拆批（7 批，各自可出版）
**SA-303 沒有提供選單元件**（只給 raw-mode 輸入）。建議擴充 `ui/src/select_menu.rs`，拆「純狀態」與「渲染」；現況首尾循環（`:156`）違反 AC-286-01，循環要做成參數。
| 批 | 內容 | 前置 | 約行數 | 解除 |
|---|---|---|---|---|
| A | `/plugin list\|install\|enable\|disable` 文字版、本會話即時載入 | SA-063 | 200–300 | SA-134 |
| B | 選單元件＋`/model`（AC-286-01～06、11） | SA-303 已合 | 500–700 | SA-356、SA-330、SA-143 的元件 |
| C | `/config` 面板與 `key=value`、`/settings` | B、key 清單 | 400–600 | SA-135 部分 |
| D | `/plugin` 選單 Installed 分頁 | A、B | 300–500 | SA-147 |
| E | `/mcp` 清單、檢視、重連、驗證 | B | 500–700 | SA-135 部分 |
| F | `/mcp enable\|disable` 持久化 | E、sa 補規格 | 200–350 | |
| G | `/effort` 滑桿與直接設定 | B、SA-179（`Pending`） | 150–250 | SA-135 部分 |

順序 A → B → C → D → E → F；G 等 SA-179。B 把 `interactive.rs:226-228` 換成單一呼叫，之後各批只改新檔。`slash_commands.rs` 不可再塞。**D：SA-063 合入前不得在選單提供 Uninstall**（`uninstall.rs:62` 仍 `remove_dir_all`）。
可直接派：A（SA-063 後）、B。**缺口：** `/mcp` 停用的儲存與 scope、檢視頁 AC（sa）；AC-286-10 用的 `verbose` 欄位不存在（lead 定 key 清單、pm 改 AC）；`/plugin` 選單文案；`/model` 是否列自訂 provider（pm）；`effortLevel` 路徑兩份 REQ 不一致（pm）。pm 應把五個下游任務的前置改成對應批次。

#### 三-4 SA-412 第 2 批（L，實作 1100～1400、測試約 1000 行；**不可派**）
**建議 lead 把第 1 批拆兩段：** 1a（舊協定伺服器請求、hook、`-p` 回 `cancel`，不等 SA-360）、1b（`input_required`，等 SA-360）。第 2 批只需 1a。
**第 2 批假設 1a 已交付：** 請求／回覆型別；可注入 `McpClientPool` 的回應者（比照 `mcp/src/pool.rs:48`）；stdio、WS、HTTP 交付且**背景回覆**（`reader.rs` 現就地寫）；`Elicitation`／`ElicitationResult` hook；依前端切換能力宣告；子代理 pool（`agent/src/subagent/mcp_run.rs:63`）。URL 模式要先送 `accept` 再停在等待畫面，**1a 介面就要留 oneshot**。
**現在可先做：** sa 補測、表單狀態機與畫面、schema 驗證（新檔 `ui/src/elicitation_form*`、`agent/src/tool/mcp/elicitation/`）。
**重用：** #1106（未合）的 `question_card/keys.rs` 讀鍵需先純搬移出共用；`stdin_gate` `Prompt`、`CancelToken`。**Esc 只回 `cancel`，不可中斷回合**（與 AskUserQuestion 不同）。網址只開 http／https。
**sa 先測：** 非 http 網址、子代理與閒置時的請求、等待是否計入工具逾時。**裁決：** 拆批（lead）；閒置請求回 `cancel`、對話框期間暫停逾時（pm）；1b 前只對舊協定宣告能力（pm，偏離 FR-400-01）。
**互斥：** SA-361 同改 `ws.rs`、`http.rs`、連線參數，建議 SA-361 先。

#### 三-5 SA-364（M，產品約 200、測試約 410 行；**兩點裁決後可派**，D-341 合入後同一位 swe 從新 main 開分支）
D-341 尚未開工（沒有 worktree）。**建議 D-341 開工前補一句：** `--resume` 不變的對照只斷言載入的對話，不斷言 `pwd`，否則 SA-364 要改它。
SA-364 沿用 D-341 的 `state::peek`、離開時改寫 `record.cwd`、`session_continue.rs`。
- 分類：新檔 `agent/src/tool/worktree_access/state/resume.rs`（沒狀態／不可信不動；路徑不存在清除；連結或 `verify` 不過保留並判 Unverified；`.git` 是目錄判 Foreign）。
- 啟動：新檔 `cli/src/commands/session_resume.rs`，由 `commands/dispatch.rs:6` 呼叫，**`async_main`（444）與 `main.rs` 不動**。條件：有 `--resume`／`--continue`、無 `--session-id`／`--worktree`、`state::current()` 為空。
- 切換比照 `setup.rs` `setup_worktree` 尾段（`set_current_dir`、`cwd_observer::entered`、`trust::rebind`、`path_rules::set_session_root`），不可只用 `exec_cwd::set`；相對路徑旗標先轉絕對（`args/launch_paths.rs:146` 改 `pub(crate)`）。
- `-p` 中止早於 MCP 啟動與模型請求；互動只提示。互動 `/resume` 改 `session_switch.rs` `Switch::activate`。`docs/usage.md:2886` 改。
- 測試 `cli/tests/it/sa364_resume_worktree.rs`。**條文改變會使既有測試失敗：** `d235_worktree_state` 的 `l3_resumed_session_can_leave`、`l8`、`l3_resumed_session_is_isolated_from_the_main_tree`、`l4_state_that_does_not_match_the_repo_is_ignored`，`d250` 的 `l7`（靜態判斷）。
**派前裁決：** (1) pm／sa：AC-189-20（不可信狀態依目前目錄）與 FR-189-28（`-p` 中止）衝突；建議檔案層不可信照舊忽略、驗證不過照 FR-189-28、指向主工作樹不清除。(2) lead：切換前已從啟動目錄載入的 MCP／專案設定不重載（比照中途進入；實際行為未查證）。
次要：`--session-id`、`--teleport` 不切換（pm）；`--restricted` 恢復到範圍外 worktree 時不切換（lead）。SA-050 第 2 批、SA-426（同檔 `session_switch.rs`）先合較省事。

### 6. D-338 Edit／Write 先讀後改（大小 M～L；產品碼約 300、測試約 300 行，另改約 20 個測試檔；估）

基準 main `acd2e3bc3`，只讀碼。條文 `REQ-250-cc-all-tools.md:86,99-112`。路徑省略 `oh-my-moda/crates/`，`agent`＝`oh-my-moda-agent/src`。**建議等 PR #1107（改 `history.rs`、多個 `loop_` 檔）合入再派。**

**紀錄放哪裡與重建**
- 新檔 `agent/history/file_reads.rs`：`{tool_use_id, canonical path, len, hash, partial}`，以 `record_raw`（`history.rs:432`）寫一行 `{"type":"file_read"}`，不進模型內容。
- **有效性＝`tool_use_id` 仍在 `recorder.snapshot()`**：壓縮摘掉的自動失效，不必另寫重建。`--resume`／`--continue` 開檔時載入；舊 transcript 沒有，需重讀。
- fork：`history/compaction.rs:181` `copy_conversation_lines` 白名單加 `file_read`。
- 子代理各有 recorder，不繼承父會話。無 recorder 的呼叫端在 `AgenticLoop` 內留回合備援。
- 寫入時機：`read` 成功（`PARTIAL view` 不算；帶 offset／limit 算）；`edit`、`write`、`NotebookEdit` 成功後以新內容更新（否則 write 後接 edit 會失敗）。

**Bash 視同讀過**
- 可沿用 `oh-my-moda-config/src/shell_reads.rs` 的 `files_read`（現用於 scoped rules，`loop_/rule_files.rs:29-55`）。認得 `cat`、`bat`、`nl`、`head`、`tail`、`sed -n`、`grep`／`egrep`／`fgrep`／`rg`；管線、重導向、替換、變數、萬用字元、`cd` 一律不認。
- 缺口：補 `batcat`；把「解析＋exit 0＋一般檔＋sed 行號」抽成共用函式（`touch_command` 在沒有 scoped rules 時提早返回）；**輸出被截斷時不可記為讀過**（截斷標記欄位未查證）。

**寫入路徑與檢查點**
- 檢查 `edit`、`write`（僅覆寫既有一般檔）、`NotebookEdit`（任何模型須完整讀取）。沒有 multi-edit。Bash 改檔、memory、計畫檔、子代理輸出檔不檢查。
- 新檔 `agent/loop_/read_gate.rs`，順序：PreToolUse hook → 權限閘門 deny → **先讀檢查** → 權限詢問；`file_gate.rs:83` 之後再驗一次（等核准期間檔案變動、`updatedInput` 換路徑）。回一般工具錯誤，不計入 permission denials。不要放進 `Tool::invoke`。
- 判定：目標不存在放行；有紀錄且 hash 相符放行；hash 不符時僅「`edit`、`old_string` 唯一、讀檔不需詢問」可改並附註；沒紀錄時僅較新 Claude（白名單：opus ≥4.7、sonnet／haiku ≥5、fable、mythos）且有 `read`、讀檔不需詢問可放行。**非 Claude 一律要求**（PM 已裁）。
- `Model::model_name()`（`oh-my-moda-model/src/traits.rs:93-96`）註解寫「never for authorization」，lead 要認可此用途並改註解。
- **上限：** `loop_/tool_call.rs` `process_tool_call` 剛好 100 行，加呼叫前要先抽出一段；`agent.rs` 798 行，不要動。

**會失敗的既有測試**（`oh-my-moda-cli/tests/it/`；測試 stub 模型 `stub`／`moda` 屬非 Claude；靜態判斷，以 CI 為準）
`sa188_notebook_edit`、`d335_edit_replace_all`、`d184_file_change_prompt`、`d250_worktree_file_isolation`、`d148_rules`、`d148_allow`、`d148_deny_tables`、`sa321_symlink_rules`、`d134_symlink_scope`、`d133_auto_order`、`d171_worktree_include`、`d183_hook_tool_input`、`d215_tool_style`、`d314_plan_mode`、`sa182_rules`、`sa346_updated_output`、`d172_readonly_modes`（未完全確認）。
修法：權限／UI 類 harness（`d148_support`、`d184_support`）改用 `claude-sonnet-5`（是否牽動其他行為未查證）；其餘腳本加 `read`；notebook 一律加 `read`。不加關閉檢查的開關。

**新測試** `d338_read_before_edit.rs`：AC-250-02-01、03-04（`cat` 可、`cat | head` 不可）；PARTIAL；write 後 edit；外部修改；`--continue`、壓縮、`--fork-session`；子代理不繼承；模型豁免與不豁免；deny 優先且不出現核准畫面；`updatedInput` 換路徑。

**裁決（已定，2026-12-31；取代原建議值）**
- lead：壓縮保留尾段的讀取仍算。
- pm（REQ-250 `:111`）：`cat a && cat b` 算兩檔；大檔給明確 offset／limit 算完整（`NotebookEdit` 同）；Sonnet 4.x 與 `moda-*` 要求先讀；**`@檔案` 附帶的內容算讀過**（截斷時依完整性標準），自動載入的指示檔不算。
- **實作補充：** `@` 附件不是 `tool_use`，上述「以 `tool_use_id` 判有效」涵蓋不到。`agent/loop_/mention_files.rs:29` 要另寫紀錄，有效性改看附件所在的訊息是否仍在 `snapshot()`。測試加 `@t.txt` 後直接 `Edit` 成功、壓縮掉後失效、`CLAUDE.md` 自動載入後仍被拒。

### 2. SA-050 第 3 批（大小 M～L；產品約 180～280、測試約 400～550 行，估；排在第 2 批合入後）

只讀碼。路徑省略 `oh-my-moda/crates/`；`A`＝`oh-my-moda-agent/src`，`C`＝`oh-my-moda-config/src`，`CLI`＝`oh-my-moda-cli/src`。假設第 2 批已有 `restricted::active()`。CC 原始實測輸出已找不到，一律以 REQ-050 文字為準。

**單一檢查點：** `C/block.rs:297` `block_decision`＋`:292` `read_fence`（判定 `A/loop_/file_gate.rs:57`，執行前 `block_gate.rs:58` 以最終參數重驗；早於 rule、hook、詢問）。

**入口清單**
| 入口 | 位置 | 要做 |
|---|---|---|
| `read`、`write`、`edit`、`NotebookEdit`、`grep` | `A/tool/{read/page,write,edit,notebook_edit,grep}.rs` | 由圍欄涵蓋（皆跟隨連結；`write` 含懸空連結要測） |
| `glob` | `A/tool/glob.rs:58` | 固定前綴在外報錯；展開到外面的結果濾掉 |
| `memory` 工具 | `A/tool/memory.rs:304,329`（`access_of` 當 Read） | 受限時一律拒絕 |
| `EnterWorktreeTool` | `A/tool/enter_worktree_tool.rs:48-81` | **會改工作目錄、擴大範圍**，見裁決 1 |
| `ExitPlanMode` 計畫檔、scratchpad（`A/scratchpad.rs:222`）、存檔工具輸出（`A/tool/output_limit/mod.rs:63`）、背景輸出檔（`A/tool/bash/spawn_background.rs:43`） | | 例外（後兩者只讀） |
| `@檔案`／`@目錄` | `A/loop_/mention_files.rs:29`、`A/mentions/access.rs:30` | 受限時 `read_fence` 回 `Some` 即涵蓋；`A/tool/read_fence.rs:18` 無 scope 時改回 `false` |
| **`/review --fix`** | `A/code_review/fix.rs:62` | **漏洞**：模型產生的 diff 以 `git apply` 套用，不過任何閘門。受限時拒絕 `--fix` |
| 子代理 | `A/tool/agent.rs` | 同一閘門；例外目錄用子代理自己的值 |
| `bash` 恢復時、MCP 工具 | | 不在 FR-09 範圍（說明註明） |
| 圖片、PDF、LSP、SendFile | 搜尋未找到 | `docs/usage.md` 註明即可 |

**FR-09 設計：** 新檔 `C/block/restricted_fence.rs`，受限時先判這層，與 `blockReads/Writes` 設定無關。允許：工作目錄（讀 `working_directories`、寫 `writable_directories`，`block.rs:183,188`）、本會話 scratchpad、本會話計畫檔（精確到檔案）、tool-results（只讀）。**不可沿用 `for_reads`**（含 `~/.claude`、`~/.ommd` 的 `READABLE`，`block/fence.rs:10`）。不放 `memory_dir`。`ExitPlanMode` 的 UUID 與 session id 可能不一致（未驗），例外以 `plan_files()` 為準。解析沿用 `C/permission/resolve.rs`。

**FR-10 現存放行管道（要堵）**
- auto 模式分類器可放行保護路徑（`C/permission/auto_scope.rs:66`）→ 受限時改 Prompt。
- `--permission-prompts auto` 直接放行（`A/loop_/prompt_answer.rs:100`）→ 受限的保護寫入不走捷徑。
- auto 模式下 PermissionRequest hook 不執行（`A/loop_/permission_request.rs:53,68`）→ 受限時要執行。不可改用 `AlwaysAsk`（hook 也會失效）。
- 只用 `OMMD_SETTINGS_FILE` 指定的設定檔沒登記為保護路徑（`CLI/setup.rs:506`）→ 受限時登記。
- allow 規則、PreToolUse `allow`、acceptEdits 現在就擋得住，只需測試。保護清單 `C/permission/protected.rs:54` 可沿用。

**錯誤字串：** 用 FR 兩句；路徑用模型原字串（`FileTarget::raw()`），清單只列工作目錄與 `--add-dir`，連結迴圈用第一句（補定，需 pm 確認）。

**測試** `cli/tests/it/sa050_file_scope.rs`：各檔案工具直接外部與經專案內連結（斷言字串、檔案不變、沒詢問、不加旗標對照）；allow／prompt tool／hook 全放行仍拒絕；`updatedInput` 改到外面；懸空連結、`..`；`@` 外部；memory、`~/.claude/skills`；例外目錄可用；子代理。AC-11 加 auto、`--permission-prompts auto`、auto 下 hook 可核准、`--fix`。另加一個覆蓋測試：凡回 `Path`／`Glob` 的內建工具受限時對外部都被拒。
**分兩 commit：** FR-09（含 memory、worktree）；FR-10（含 `--fix`、`--help`、usage）。
**已知限制（建議記錄，不做）：** 判定與開檔非原子；硬連結偵測不到。
**裁決（建議值）：** (1) 受限時範圍以啟動目錄＋`--add-dir` 為準，拒絕進入範圍外 worktree（pm／lead）；(2) managed、`--settings` 的 `additionalDirectories` 算（pm）；(3) `@檔案` 受限（pm）；(4) `--plugin-dir` skill 附屬檔照擋（pm）；(5) 拒絕整個 `--fix`、auto 模式執行 PermissionRequest hook（lead）。
**第 2 批審查要確認：** `worktree add` 走受限 git 寫法，否則受信任資料夾仍跑 repo 的 post-checkout hook（`A/repo_git.rs:49`，同第 1 項第 1 點）。
**互斥：** 改 `C/block.rs`、`A/loop_/{block_gate,permission_request,prompt_answer}.rs`、`C/permission/{protected,auto_scope}.rs` 的工作；進行中分支未核對。D-338 同改檔案閘門路徑，不並行。

### 3. D-353、D-345（兩張都可派，不需裁決）

基準 main `94dbd8644`，只讀碼。路徑相對 `oh-my-moda/`。`tests/it/main.rs` 依序在 `mod d339_config_secrets;` 後加 `d345_bare_agent`、`d353_stop_warning_once`。

#### D-353 Stop hook 警告印兩次（XS）
- **根因：** `crates/oh-my-moda-hooks/src/hook/stop.rs:129-133` `failed()`：`format_hook_failure` 的 summary 已含 stderr，又附加 `: {detail}`（同一份 stderr）。逾時、無法啟動同路徑。
- **修改：** `failure: Some(format!("({})", format_hook_failure(code, &stderr)))`，刪 `summary`、`detail`。不改 `format_hook_failure`（其他事件共用）。
- **測試：** `hook/stop/tests.rs` 測 `Failed{code:Some(1)}` 與 `TimedOut` 各只出現一次；`cli/tests/it/d353_stop_warning_once.rs`：hook `echo D353-MARK >&2; exit 1`，exit 0、請求 1 次、stderr 中標記出現 1 次（輔助沿用 `sa348_missing_script.rs`）。既有測試只比前綴，不受影響。
- **互斥：** PR #1107 同檔不同區塊。

#### D-345 `--bare` 下 `--agents`＋`--agent` 沒套用（S）
- **根因：** `crates/oh-my-moda-agent/src/agent.rs:575` `system_prompt_parts` 的 `if self.bare` 分支在呼叫 `replacement_prompt()` 之前就返回；代理本身有解析（`commands/default.rs:203`、`session_agent.rs:104,155`）。
- **工具限制讀碼判斷已生效**（`default.rs:234`、`interactive.rs:135` → `tool_filter::apply`）；需求寫「沒套用」可能有誤（SA-394 實測的代理沒有 `tools` 欄位）。未執行驗證，由整合測試確認；若沒限制到，回報 lead。
- **修改：** `agent.rs` 已 798／800 行，**不可原地加行**：bare 分支搬到新檔 `agent/system_prompt_bare.rs`；`before` 首段改用 `replacement_prompt()`，無值才用原身分句；CWD、Date、append 照舊。`docs/usage.md` 的 `--bare` 補一句。未選代理時輸出不變。CC 是否保留 CWD／Date 未驗。
- **測試：** `cli/tests/it/d345_bare_agent.rs`：system 含代理內文且 tools 恰為 `["read"]`；拿掉 `--agent` 對照不含；`--bare --agent nosuch` exit 1、0 請求。`bare_system_prompt_parts` 維持通過。
- **互斥：** PR #1106、#1107 改 `agent.rs`（#1106 分支上已 800 行），`usage.md` 另有 #1097、#1108。

### 4. SA-132、SA-136

**前提：** SA-116 第 2 段 PR #1108 仍 OPEN（查詢時 head `f1fe1ead7`）。兩單要等它合入。下列行號取自 `6deb40e60`，之後只有 `status_view.rs` 改 2 行。順序 SA-132 → SA-136（同改 `status_view.rs`，不並行）。路徑省略 `oh-my-moda/crates/`。
**共用掛點** `oh-my-moda-cli/src/interactive/status_view.rs`：`Status`／`describe()`／`render()`（`:30-39`、`:98`、`:157`，`Connection` 固定最後）、閒置 `command()`（`:55`、`:73-80`）、回合中 `show()`（`:211-223`，新增的磁碟讀取要在 `terminal_output::print` 閉包外）。
`handoff/SA-132-*`、`SA-136-*` 同名舊檔實為 SA-141／145，勿用。

#### SA-132 Marketplace auto-update 列（S，約 150＋150 行；**要先裁決**）
- **裁決（pm／lead）：** ommd 沒有任何 marketplace 自動更新功能（排在 SA-325 `Blocked`）。A（建議）：只做唯讀列，解析 managed 的市集名稱、來源型別、`autoUpdate`，只列政策停用者；風險是未列出的市集實際上也不會更新，可能誤解。B：SA-132 改 Blocked，併 SA-164／SA-325。
- **A 的設計：** 新檔 `oh-my-moda-config/src/settings/managed_marketplaces.rs`（路徑用 `managed_path::managed_settings_path()`，讀檔用 `broken_files::read_layer_file`；接受 `additionalMarketplaces` 別名）。原因字串 `disabled by managed settings (autoUpdate: false)`、`disabled by DISABLE_AUTOUPDATER`（有 `FORCE_AUTOUPDATE_PLUGINS` 除外）。只印 `name@<型別>`，不印路徑或 URL。每次 `/status` 重讀；`spawn_blocking`＋5 秒，逾時或壞檔顯示 `unknown`。插在 `Connection` 前，同步改 `status_view/tests.rs`。
- **測試：** `tests/it/sa132_status_marketplace.rs`，以子行程 `OMMD_MANAGED_SETTINGS_FILE` 注入；AC-123-01～04、壞檔、URL 憑證不外洩。

#### SA-136 `/status` 診斷清單（L，約 450＋300 行，建議拆兩段）
- **可沿用：** `subagent::files::load`、`commands/doctor/agent_files.rs`、`SkillCatalog::warnings()`、`settings/keybindings.rs:176,215`、`tool/sandbox/availability.rs:42-56`、`inspect_permission_rules()`、`settings/tool_matcher.rs:63,87`。
- **缺：** output style 解析錯誤被吞（需回報函式）、permission「被覆蓋」判定、hook matcher 無效 regex 與來源檔、不可讀目錄目前靜默略過（要顯示 `check failed`）。
- **不要合併舊分支 `SA-136-swe-ommd-rc11`**（只查 `PreToolUse`、一律當 regex，與 `hooks/src/hook/matcher.rs:6-33` 現行語意不符）。
- **設計：** `interactive/status_view/diagnostics.rs` 加子目錄一類一檔，清單字母序；各類 `spawn_blocking` 隔離（panic 算 `check failed`），與連線檢查並行；輸出在 `Connection` 後；全部通過印 `Diagnostics: no problems found`；全程唯讀。
- **遮蔽（FR-127-05）：** 規則只印 list、工具名、層級；解析錯誤只給行列號；文字過 `strip_terminal_controls`。
- **裁決（建議值）：**「被忽略」＝無效規則、`error` 非空、與 deny／ask 相同的 allow；regex 只報語法無效（MCP 工具名動態）；每次即時計算；只做 `/status`；agent 第一版不含外掛。
- **分段：** 1 框架＋五類定義檔與 keybindings（不得對未檢查類別宣稱無異常）；2 sandbox、permission、hook matcher。
- **測試：** `tests/it/sa136_status_diagnostics.rs`；AC-127-01～07、機密不回顯；root 下 AC-06 偵測後略過。

**互斥：** #1108（硬前置）；#1106（`tool_matcher.rs`，只呼叫）；#1107、#1097（`tests/it/main.rs` 登記行）。未驗：`ValidationReport` 欄位、CC 的 `autoUpdate` 預設值（依 REQ-164 轉述）。

### 5. SA-361 規格；SA-220 與 SA-301 順序

#### SA-361 `headersHelper`（M，單一批次；實作約 500、測試約 650 行，估）
條文 `oh-my-moda/docs/requirements/sa/REQ-396-mcp-headers-helper.md`。`crates/` 內零命中，12 條 AC 都要做。路徑省略 `oh-my-moda/crates/oh-my-moda-`。
- **設定：** `config/src/mcp.rs:20-102` 加 `headers_helper`（非字串／空字串警告一次，stdio 忽略）；同步 `cli/src/commands/mcp/config.rs`、`config/entry_format.rs`、`add_json.rs:22,64`、`session_load.rs:222`。
- **來源：** 新增 `config/src/mcp_source.rs`（User／Local／Project／Flag／Agent*）；**未標記視為 Project**。標記點 `session_load.rs:135`、`mcp.rs:163`、`agent/src/subagent/mcp_servers.rs:69`、`health.rs:30`。現有 `flag` 欄位不能判來源（代理內嵌也會設）。
- **執行器：** 新增 `mcp/src/headers_helper.rs`：來源需信任且 `trust::level == Exact` 才跑；`sh -c`、stdin null、`process_group(0)`、10 秒後 `killpg`、stdout 上限 64 KB、stderr 丟棄；清金鑰；`child_registry` 加群組旗標。
- **合併與生命週期：** helper 值用 `HeaderMap::insert` 覆寫；保留名單（`http/headers.rs:8-22`）略過要警告；全部 `add_secret`。`HttpConnection.headers` 改可替換；`connect`、`reinitialize`（`http.rs:322`）、`restore`（`reconnect.rs:115`）前刷新，helper 放在 `MCP_TIMEOUT` 計時外；401／403 重送放新檔 `http/helper_auth.rs`，只重送 `tools/call` 一次（`http.rs` 已 535 行）。WebSocket：`ws.rs:48-59`。`sse` 未支援，不接。
- **健康檢查：** `health.rs:46` 外層 5 秒改 5+10。
- **測試：** `cli/tests/it/sa361_mcp_headers_helper.rs`（超過 500 行拆 `_trust`、`_env`），`main.rs` 在 `mod sa359_support;` 後登記，沿用其 stub；`config/src/mcp.rs` 檔內測試已在基準，不可加。
- **AC 缺口重點：** 04／09／11（來源區分、分來源清環境、cwd）完全沒有；07 只有 404 重送；12 的 `--safe-mode` 是否不載 MCP 未查證。
- **裁決（建議值）：** pm：有 helper 的伺服器，成功結果也遮蔽（現只遮 `isError`）；`.mcp.json` 核准畫面顯示 helper 命令原文。lead：短值也照 FR 全遮；404 重新初始化算重新連線。
- **互斥：** SA-384（外掛 MCP，之後啟動時要標來源）；#1107、#1097 小衝突。backlog 排在 SA-396、384、369、370 之後。

#### 順序：**SA-220 先於 SA-301**
1. SA-220 規格完整（REDO-followup 單第 2 項），且是 `Redo`、有已知 FAIL。
2. SA-301 的 FR-283-04／AC-283-05 依賴 `WorktreeRemove` hook，實作在 SA-343（`Blocked`）。
3. `session rm` 呼叫頂層 `rm`；SA-301 之後只需在 `SessionCommands::Rm` 多傳兩個選項。共用面只有該函式簽章、`dispatch.rs` 不同行、`tests/it/main.rs`。
4. 現行 `rm` 只刪紀錄與 log、不刪 worktree，SA-301 延後不會遺失資料。

**派 SA-220 前要改一處（pm）：** AC-219-05 第二句假設 `rm` 拒絕 dirty worktree，main 沒有這個檢查（`commands/background/rm.rs`）。建議該句移到 SA-301 驗收，SA-220 只驗「`session rm` 與 `rm` 行為相同」，否則 qa 可能再判 FAIL。
**SA-301 寫規格時：** base commit 已由 D-248 記在 `record.worktree.base`；`agent/src/tool/worktree_access/changes.rs:25-100` 可沿用（比對原目錄 HEAD，非 upstream）；`entry == Existing` 的 worktree 是否刪除需裁決。

### 1. SA-050 單複核

只列問題，未改單。讀碼，未執行。路徑省略 `oh-my-moda/crates/oh-my-moda-`。

**派工前要改（3 項）**
1. **裁決 6 照字面做仍會執行專案的 git 設定。** `agent/src/repo_git.rs` `command()` 只在 `session_level() == Untrusted` 時走受限寫法；資料夾已受信任時直接執行原生 git，`core.fsmonitor` 等會跑。單上應寫明：`restricted::active()` 為真時，`command_at` 與 `restrict_tool_at` 一律走未受信任分支，不論信任層級。測試：已信任資料夾＋`core.fsmonitor` 寫標記檔。
2. **設計 5 與 AC-050-14 依賴 ommd 沒有的功能。** `*/src` 內沒有 `enabledPlugins`；外掛啟用只看 registry 的 `enabled`（`cli/src/session_plugins.rs` 的 `load_from_registry`）。「`--settings`／managed 的 `enabledPlugins` 啟用的照常載入」無法實作。需 lead／pm 擇一：本單只做「registry 外掛全部不載入」、AC-050-14 的外掛部分延後；或另立 `enabledPlugins` 需求。
3. **AC-050-13／14 的外掛 MCP 測不了。** ommd 不支援外掛 MCP（`agent/src/plugin/unsupported.rs:16` 只計數警告）。單上應註明該部分不驗。

**遺漏（4 項）**
4. 清單「旗標」段的 `Preview::new`（`config/src/settings_env.rs:147`，`respawn` 用）與 `project_allow::find` 要另收**紀錄的**受限旗標；設計 1、7 都沒寫。只靠行程全域值，未受限的 shell 做 `respawn` 時會照受限前的來源判斷代理與信任。
5. 設計 8（不可過濾）沒有分到任何 commit。應在 commit 1（該次改 `block.rs`），附測試：受限時沙箱仍禁寫設定檔。
6. REQ-050「第 2 批補充」的三條對照 AC 沒列進任何 commit：逾期逐字稿仍在（commit 2）、`--add-dir` 的 `AGENTS.md` 不在請求、`mcp list` 無啟動紀錄（commit 3）。裁決 5 的「改寫設定的 `mcp`／`plugin` 子命令 exit 1」與裁決 6 的「不帶專案慣例」也沒有指定測試。
7. `cli/src/main.rs` 現 197 行、上限 200。commit 1 要在 `:125` 之前加初始化，D-350 也要在同檔加行。單上應寫明併入 `args::launch_paths::apply` 那一行或在該函式內做。

**文字矛盾（1 項，輕微）**
8. 設計 3 寫「只影響本次會話」，但 `import`、`auto-mode reset`、`statusline` 子命令是一次性行程，沒有本次會話可影響。應寫：子命令 exit 1、檔案不變（同裁決 5）；會話內的斜線命令才是只影響本次會話。

**其餘：** 三個 commit 的分法可行。`cli/src/setup/version_gate.rs` 在 `main.rs:125` 之前讀設定，但只讀 managed，不受影響。

### Lead 裁決（2026-12-31，第 4、5 項）

- **SA-361**：採用規格。技術面兩點照建議值：短值也全部遮蔽；404 重新初始化算重新連線，要重跑 helper。成功結果遮蔽、核准畫面顯示命令原文兩點由 pm 裁決。
- **SA-220 先於 SA-301**：同意。AC-219-05 第二句請 pm 移到 SA-301。
- **SA-136**：採用規格，分兩段，等 #1108 合入。遮蔽與「被忽略」的定義照建議值。
- **SA-132**：lead 建議 B（併入 SA-325），等 pm 裁決。

### Lead 裁決（2026-12-31，第 2、3、6 項）

- **SA-050 第 3 批**：採用。第 (1)、(5) 點照建議：範圍以啟動目錄與 `--add-dir` 為準，拒絕進入範圍外的 worktree；受限時拒絕整個 `/review --fix`，auto 模式照常執行 PermissionRequest hook。第 (2)～(4) 點與錯誤字串由 pm 裁決。排在第 2 批合入後。
- **D-353、D-345**：採用，派工單 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-353-D-345-lead.md`。
- **D-338**：採用，等 #1107 合入。壓縮保留尾段的讀取仍算讀過。`model_name()` 可用來決定是否要求先讀，因為這是防止誤改的檢查，不是授權；沒有名稱或認不得時一律要求先讀，並更正該註解。其餘由 pm 裁決。

### 第二輪（2026-12-31，格式同前）

1. **D-341**：條文已補（REQ-189 FR-189-30、AC-189-19、38、39，commit `a5e5d44cd`），更新上一批的 4b 規格，補到可以直接派工。
2. **D-358 與 `--bare` 仍啟動使用者層 MCP**：依 `/home/ubuntu/Workspace/oh-my-moda/handoff/REQ-revise-20261231-sa.md` Reply 的 D 段，查根因。預期兩者能共用「是否為 bare」的單一判定；列出所有只看 `--bare` 旗標、沒看環境變數的位置。與 SA-050 第 2 批的 `restricted::active()` 是否同檔，要寫明先後。
3. **D-356**：依同一份 D 段的處置寫規格，每個旗標一小段。能合成一張 PR 的就合併。
4. **D-342、D-350、D-351、D-352、D-347**：上一批已有規格，只需核對 main 前進後行號與互斥是否仍正確。

### 第二輪 2：D-358＋D-359 派工規格（S，一單一 PR，**可派**）

產品約 12 檔、60 行內，測試 250～350 行（估）。只讀碼；重現結果引用 SA 的 D 段。`cli/`＝`oh-my-moda/crates/oh-my-moda-cli/src/`，`agent/`、`config/` 同理。
**根因**
- D-358：`cli/setup.rs:232-234` 把環境變數併進**區域變數** `bare`，只影響 `Settings.bare`；`args.bare` 仍 false，所以代理檔、外掛照載，工具不縮減，壓縮後重讀走非 bare。
- D-359：`cli/setup.rs:124-180` `resolve_mcp_config` 不看 bare，只有 `:172` 的 `blocked || strict_mcp_config` 跳過各層。
- 同源（未實測）：使用者層或 `--settings` 的 `env` 設 `CLAUDE_CODE_SIMPLE=1` 不啟用 bare（只用 `launch_var`），違反 FR-021-01／AC-021-13。

**只看 `--bare` 旗標、不認環境變數的位置**
- `args.bare`：`cli/interactive.rs:104,132`、`cli/commands/default.rs:186,193,197`、`cli/session_agent.rs:325,337`、`cli/remote_control/host_tools.rs:41,47,62`（`:47` 只用環境變數時 hooks 會執行）。
- `cli/commands/` 子命令傳 `false` 且不呼叫 `with_bare`（連 `--bare` 旗標都不認）：`agent_prompt.rs:18`、`forward_subagent.rs:10`、`session/mod.rs:20`、`subagent/mod.rs:11`、`plugin/mod.rs:78`、`plugin/install.rs:51`、`ultrareview.rs:87`、`setup_token.rs:20`。
- 完全不看：`resolve_mcp_config`、`agent/context_command.rs:483-484`（`ommd context`）、`cli/remote_control/session.rs:94`。
- 讀 `Settings.bare`／`Agent.bare` 的下游不用改。`host_tools.rs:61` 的 `Settings{bare:true}` 另有用途，勿動。

**設計：啟動時判定一次，寫回 `args.bare`**
1. `config/settings_env.rs` 新增 `bare_requested()`：任一變數 `launch_var == "1"`，或 `source(n)` 有值且行程值 `"1"`（專案、local 層天然排除）。
2. `cli/setup/settings_env.rs` `apply` 末尾比照 `apply_safe_mode_env`：成立則 `args.bare = true` 並把兩變數寫成 `1`。
3. `cli/setup.rs:232-234` 刪環境判斷。
4. `cli/setup.rs:172` 加 `|| args.bare`；`--mcp-config` 照常。
5. 子命令改傳 `args.bare`、接 `.with_bare`；`plugin/install.rs` 要在 `register_tool` 之後套用限制。
6. `handle_context_command` 加 `bare` 參數。
7. `commands/background/trust.rs` 加 `keep_bare`（比照 `:152`），`daemon.rs` 寫紀錄時呼叫。

不動 `main.rs`、`default.rs`、`interactive.rs`、`agent.rs`。
**測試**（`main.rs` 在 `d339_config_secrets` 後登記；環境變數設在子行程上）
- `d358_bare_env.rs`：`--bare`、兩個環境變數三者對照工具清單、system prompt、代理檔、外掛 skill、hooks；AC-021-13 四層來源；壓縮後不載回；一個子命令帶 `--bare`；`--bg` 紀錄含 `--bare`。
- `d359_bare_mcp.rs`：使用者層與已核准專案層 stub 不啟動，`--mcp-config` 啟動，附非 bare 對照。
- `agent/context_command/tests.rs:263` 跟著改簽名。

**與 SA-050 第 2 批：建議本單先合。** `restricted::init` 在 `settings_env::apply` 之前、bare 判定在之後，順序不衝突；實際衝突點是 `setup.rs:172`（兩條件都保留：`|| args.bare || args.restricted`）。SA-050 的 worktree 目前有未提交的 `setup.rs`，合併後在其交接單註記要合 main。
**其他互斥：** open PR 未改本單的主要檔案（`context_command.rs` 未查）。
**裁決（lead，建議值）：** managed 的 `env` 可啟用 bare；子命令與 `ommd context` 併入本單；背景紀錄保留 `--bare`。
**未驗：** bare 下 statusline 是否照跑、stream-json init 是否符合 FR-021-12。

### 第二輪 3：D-356 派工規格（3 個 PR，順序 1 → 2 → 3）

只讀碼；`crates/` 在 `ffd01869e`～`5c7dca2ef` 無變動。路徑省略 `oh-my-moda/crates/oh-my-moda-cli/`。

#### PR-1：移除 `--dry-run`、`--startup-download`，加 `--chrome`（S，**可派**，一點要 pm 先改條文）
- **`--dry-run`：** 刪 `src/args.rs:309-311`（無讀取端；`import`、`purge` 的同名旗標保留）。
  - **條文衝突：** REQ-050 FR-050-13（`:49`）、AC-050-12（`:108`）仍要求 `--restricted --dry-run` 併用。pm／sa 要先改；`tests/it/sa050_restricted.rs:148-155` 改為斷言 exit 2（`allowedCommands` 那半保留）。
- **`--startup-download`：** 刪 `args.rs:62-64`、`commands/default.rs:146-147,482`（下一分支改為首分支）、`workspace_trust.rs:98`、`setup/endpoint_trust.rs:33`、`setup/proxy_check.rs:66`、`startup.rs:10,109-180`、`main.rs:50` 的 `use`；刪 `tests/it/startup_test.rs` 與 `tests/it/main.rs:510`。`--file` 保留。
  - `tests/acceptance/SA-078.sh` 整支失效（qa）；backlog SA-078 加註；changelog 寫明移除。舊背景紀錄 argv 含這兩個旗標時 `respawn` 會解析失敗（未驗）。
- **`--chrome`（REQ-024 FR-024-03～05）：** 改 `args.rs:222-230` 說明；刪死碼 `chrome_enabled()`（`:358-362`）；`debug::init` 成功後記 `--chrome ignored: …`（帶 `--chrome` 才記，不放 `main.rs`）。測試擴充 `tests/it/no_chrome.rs`；AC-024-05 指令過期（應為 `--test it no_chrome`）；SA-024 一併結案。

#### PR-2：`--prompt-suggestions` 的 `-p` 語意（M，PR-1 後派）
- **現況：** `args.rs:239-241`，值只寫進 `agent.rs:64,312`，沒有讀取端。
- **設計：** 改 `Option<bool>`（可省略值，接受 true/false/1/0/yes/no/on/off），**預設改關閉**；條件檢查與錯誤訊息照 CC（`ommd-sandbox/sa-tmp/d-356/out/suggest_text.txt`），送請求前結束。新檔 `commands/default/prompt_suggestion.rs`，在 `default.rs:262`、`default/print_stream.rs:182` 的 `turn_report::print` 後、僅回合成功時呼叫；請求比照 `agent/src/loop_/compact_request.rs:23-50`（暫除 recorder、sink），用量記 `run_budget::record`，預算用盡不發；失敗靜默。事件 `prompt_suggestion{suggestion,uuid,session_id}`。`default.rs::run` 只能下修。互動傳 `false` 仍合法。
- **測試：** `tests/it/d356_prompt_suggestions.rs`：AC-046-05、06 含對照；不帶旗標請求數不變；非法值 exit 2。
- **裁決：** 與 SA-198（FR-198-06 同一事件）重疊，做完後 SA-198 只剩互動部分（lead／pm）；事件放 `result` 之後、用量不計入該 `result`（建議，CC 未實測）。
- **派前確認：** worktree `SA-346-swe-20262788` 對 `default.rs`、`print_stream.rs` 有 commit，是否已合入未驗。

#### PR-3：`--tmux`（M，**先裁決再派**）
- **現況：** `src/app.rs:666-708` 只開固定名的空 shell，缺 tmux 只警告。
- **設計：** 新檔 `commands/tmux.rs`，刪 `app.rs` 舊段並下修 baseline；`Option<String>`（只接受 `classic`，`require_equals`）；在 `main.rs:147` 信任判定後、`:151` 建 worktree 前依序檢查 `-w`、TTY、tmux 存在；父行程不建 worktree，`tmux new-session -A -s <repo>_worktree-<name>` 執行自身（去掉 `--tmux`、加 `--worktree=<name>`），名稱中 `.`、`:` 要換掉；已在 tmux 內用 `new-session -d`＋`switch-client`（CC 未實測）。worktree 沿用目前不存在（`setup.rs:56-120` 一律 `add -b`），AC-054-04 需要新增。
- **裁決（lead）：**
  - **R1 擋派工：** `sensitive_command` 會清掉金鑰（D-280），且已有 tmux server 時新會話取 server 的環境，子 ommd 可能無法認證；`-e KEY=值` 會讓金鑰出現在 argv，**不可用**。選項：專用 socket `-L`（AC-054-04 的指令要跟改），或只支援檔案／helper 認證並寫明。
  - R2：worktree 沿用建議只限 `--tmux`。
- **測試：** `tests/it/d356_tmux.rs`（獨立 `TMUX_TMPDIR`）。`tests/acceptance/D-280.sh:295-301` 用裸 `--tmux` 會失敗（qa）。FR-054-08 已核准，不是待決。

**互斥：** PR-1 與 SA-050 第 2 批同改 `args.rs`、`main.rs`、`sa050_restricted.rs`；SA-050 禁止刪既有斷言，AC-050-12 由 PR-1 處理後通知該 swe 合 main。PR #1097、#1106～1108 只有登記行與 `usage.md`。

### 第二輪 4：D-342、D-347、D-350、D-351、D-352 核對（main `ffd01869e`）

**行號全部仍正確：** `66a02d27a` 之後 main 的 `oh-my-moda/crates` 沒有任何 commit。五張在 backlog 都是 `Pending`、沒有 worktree。
**互斥更新**（比對 open PR #1097、#1106～1108、#1114 與 worktree `SA-050-swe-20262787`、`D-346`、`D-340`、`D-312`）：

| 單 | 結果 |
|---|---|
| D-342 | 無重疊，可派 |
| D-347 | 只有 `tests/it/main.rs`、`docs/usage.md` 登記行（#1108、D-346、D-312 等），可派 |
| D-350 | 新增：SA-050 第 2 批也改 `config/src/lib.rs`；`out_macros` 那一行必須維持在所有 `mod` 之前，解衝突時要看。`launch_paths.rs` 不在 D-350 範圍。#1108 的 `cli/src/main.rs` 仍是 197 行，餘裕不變 |
| D-351 | `events.rs` 沒有進行中的改動（上一批「未比對」已補核對），可派 |
| D-352 | d202、ac08、boot1 的檔案沒有進行中的改動，可派 |

**另需注意：** `D-346` worktree 正在改 `loop_/permission_request.rs`、`tool_permission.rs`、`skill_call.rs`（含未提交），與 SA-050 第 3 批、D-338 重疊，兩者都要排在 D-346 之後。

### 第二輪 1：D-341 派工規格（S，**可派**；取代上一批 4b）

條文 REQ-189 FR-189-30、AC-189-19（第 3 點）、38、39（`a5e5d44cd`）。main `ffd01869e`。路徑省略 `oh-my-moda/crates/oh-my-moda-`。
**根因：** `cli/src/app.rs:498` → `most_recent_for_cwd`（`agent/src/cli_session_store.rs:271`）只比對 `record.cwd` 完全相等，不看 worktree 狀態。
**規則：** 會話的歸屬目錄＝有狀態檔且 `verify_at` 通過 → `state.worktree`；否則 `record.cwd`。
**實作**
- `agent/src/tool/worktree_access/state.rs`：新增唯讀 `peek(id) -> Option<WorktreeState>`（沿用 `load:241`、`file_in:187`、`verify_at:141`，不改行程狀態）。
- 新檔 `cli/src/session_continue.rs`：`most_recent(store, cwd)`，依 `list_sessions()` 順序比對歸屬目錄，保留 `PLACEHOLDER_ID` 排除與 `task_compatible`（`agent/src/session_task.rs:45`）。
- `app.rs:498` 改呼叫；`async_main` 基準 444 行，不得變長。`cli/src/session.rs:281` 另有同寫法，確認無呼叫端需改。
- `docs/usage.md` 的 `--continue` 說明。

**要處理的邊角：** `--worktree` 啟動的會話，`record.cwd` 就是 worktree（`cli/src/main.rs:151-156` 先切目錄）。`ExitWorktree` 清掉狀態後會仍歸 worktree，與 FR「離開後歸回原目錄」不符（`remove` 時目錄已不存在，該會話再也 `--continue` 不到）。修法：離開時把 `record.cwd` 改成 `original_dir`，或保留一筆「已離開」的歸屬；請 lead 選，建議前者。
**測試（`cli/tests/it/d235_worktree_state.rs`）：** 改 `l8_continued_session_can_leave`（`:220`，改在 worktree 內執行）；新增 AC-189-38、39 各一、`--worktree` 啟動後 `remove` 再 `--continue` 一例；`l3_new_and_forked_sessions_cannot_leave`（`:225`）的 `--continue --fork-session` 一例要調整；互動與 `-p` 同函式，測 `-p` 即可。
**大小：** 程式約 50、測試約 90 行。
**互斥：** SA-364（`Pending`，main 未實作；同改 `app.rs`、`state.rs`、REQ-189，建議併給同一 swe 先後做）；SA-384（`In Progress`，是否改 `app.rs` 未確認）。開啟中的 PR 沒有改 `state.rs`。

### Lead 補記（2026-12-31）：D-338 條文更新

pm 重裁：`@檔案` 帶入的內容**算**讀過（CC 2.1.358 實測），自動載入的指示檔仍不算。第 6 項規格中「`@檔案` 第一版不算」作廢，以 REQ-250 為準。

### Lead 裁決（2026-12-31，第二輪第 3 項 D-356）

- **PR-1**：採用。等 pm 改完 AC-050-12，且 SA-050 第 2 批合入後再派，避免 `args.rs`、`main.rs` 衝突。
- **PR-2**：採用。事件放在 `result` 之後，用量不計入該 `result`。SA-198 只留互動部分，請 pm 註記。
- **PR-3 R1**：使用預設的 tmux socket，**不傳遞金鑰**（不用 `-e`、不寫檔、不改 tmux 的全域環境）。在建立 worktree 之前判斷認證來源：憑證庫、設定檔、`apiKeyHelper` 可以用；只有環境變數時結束碼 1，說明 tmux 內讀不到，並指向 `ommd auth login`。錯誤訊息只寫變數名稱，不寫值。
- **PR-3 R2**：沿用既有 worktree 只限 `--tmux`。
- 順序 PR-1 → PR-2 → PR-3；PR-3 排在 Low。

### 第三輪（2026-12-31，格式同前）

依序補到可以直接派工，每完成一項就通知 lead：

1. **SA-426**（`--continue` 別名，Low）：確認是否能併入 D-341 同一張 PR。
2. **SA-350 與 D-354**（`!` 命令；`/run` 不再執行命令）：pm 指定同批合入。與輸入層任務 SA-396、SA-357、SA-098、SA-304 的先後要寫明。
3. **SA-304**：它是 SA-135、143、356、330、134 的前置，請拆成可獨立出版的小批次。
4. **SA-412 第 2 批**（第 1 批等 SA-360）。
5. **SA-364**：規則與 D-341 同檔，寫明由同一位 swe 先後做的順序。

### 插隊（2026-12-31，最優先，先於第三輪）

SA-415（REQ-401，依參數比對的權限規則）與 SA-416（REQ-402，MCP `requiresUserInteraction`）是部署版現行漏洞，pm 列為下一批最優先。請各寫一份可直接派工的規格，SA-416 先交：

- **共通**：所有權限入口的清單（一般工具、檔案工具、`Skill`、子代理、MCP、`updatedInput` 改寫後、背景子代理、stream-json、remote control），逐一寫明要改的位置。漏一處就是漏洞。
- **SA-416**：能否沿用既有「只有使用者能核准」的機制（`always_ask`，`permission_request::may_approve`）；標記從 `oh-my-moda-mcp` 傳到閘門的路徑；重新列出工具後如何更新。
- **SA-415**：判定不出參數值時 deny 視為命中；CC 工具名稱與參數名稱對應到 ommd 的工具與欄位；確認既有的 `Bash(git:*)` 等前綴寫法完全不變，列出要新增的對照測試。
- 與 D-346（`3d1c1fbcc`，`loop_/permission_request.rs`、`tool_permission.rs`、`skill_call.rs`）及 SA-384 的衝突點，寫明應以哪個分支為底。
