# 功能描述

為 ommd 引入 agent teams：單一 lead 會話協調多個獨立 teammate（各自獨立 context window、獨立 API 請求），具備（1）lead 與 teammate 的雙向通訊（訊息自動送達＋mailbox 持久化）、（2）共享任務清單（pending／in progress／completed、相依阻塞、檔案鎖定認領）、（3）in-process 與 split-pane 兩種顯示模式、（4）以 subagent definition 定義 teammate 角色。

背景：此為 Claude Code 的實驗性功能（`CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`，預設關閉）。ommd 目前完全沒有 team／mailbox／shared task list 概念（2026-12-05 檢索：README 總表無任何 agent-teams／team-mode 列；REQ-035 agent、REQ-084 agent view、REQ-071 forward-subagent-text、REQ-140 cross-session messaging 皆非本功能）。ommd 自身以外部 herdr 編排多代理，但那是開發流程工具，不是產品內建能力；本 REQ 處理的是「產品內建」的對齊。

**實驗性、M3、且須經 PM 裁決；與 REQ-035/084/126/140 有交集，落地順序與範圍須 PM 裁決。**

# 來源（官方文件逐字引用，2026-12-05 讀取）

來源：https://code.claude.com/docs/en/agent-teams.md（Orchestrate teams of Claude Code sessions）

> "Agent teams are experimental and disabled by default. Enable them by setting `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1` in your settings.json or environment. Agent teams have known limitations around session resumption, task coordination, and shutdown behavior."

> "Agent teams let you coordinate multiple Claude Code instances working together. One session acts as the team lead, coordinating work, assigning tasks, and synthesizing results. Teammates work independently, each in its own context window, and communicate directly with each other. You can also talk to any teammate directly without going through the lead."

> "Spawning teammates also requires an interactive session. In non-interactive mode with the `-p` flag, including Agent SDK sessions, Claude doesn't spawn teammates, and a subagent that Claude names runs as an ordinary subagent even with agent teams enabled."

啟用與顯示模式：

> "**In-process**: all teammates run inside your main terminal. Use the up and down arrow keys in the agent panel to select a teammate, then press Enter to view it and type to message it directly. Works in any terminal."
> "**Split panes**: each teammate gets its own pane. You can see everyone's output at once and click into a pane to interact directly. Requires tmux, or iTerm2."
> "With `"auto"`, teammates open in split panes when you run Claude Code inside tmux or iTerm2, and run in-process in other terminals."（`teammateMode` 設定；`--teammate-mode` 旗標為實驗性，不列入 `--help`）

Teammate 模型選擇順序（先匹配者勝）：

> "Claude Code picks each teammate's model from the first of these that applies:
> 1. The model your spawn prompt names for that teammate.
> 2. For a teammate spawned from a subagent definition, the definition's `model`, where `inherit` selects the lead's model.
> 3. `CLAUDE_CODE_SUBAGENT_MODEL`, when it's set to anything other than `inherit`.
> 4. The lead's current model."
> 「Before v2.1.251, CLAUDE_CODE_SUBAGENT_MODEL came first in this order.」`CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1`（v2.1.257+）時 1、2 不適用。「`teammateDefaultModel` was removed in v2.1.234」。

`availableModels` 白名單對 teammate 的處理：

> "Family alias such as `opus`: On the Anthropic API and Claude Platform on AWS, Claude Code runs the teammate on the newest version of that family the allowlist permits… Any other blocked value… Claude Code runs the teammate on the lead's model instead."

Teammate 行為：

> "A teammate's model and fast mode are fixed when it spawns."
> "Each teammate has its own context window. When spawned, a teammate loads the same project context as a regular session: CLAUDE.md, MCP servers, and skills. If you start the lead with `--setting-sources`, teammates load from the same restricted list of sources. … A teammate also receives the spawn prompt from the lead. The lead's conversation history does not carry over."
> "**Automatic message delivery**: when teammates send messages, they're delivered automatically to recipients.
> **Idle notifications**: when a teammate finishes and stops, it automatically notifies the lead and includes its final answer in the notification. A teammate whose turn ends on an API error notifies the lead that it failed and includes the error text.
> **Shared task list**: agents that have the Task tools can see task status and claim available work."
> "Task claiming uses file locking to prevent race conditions when multiple teammates try to claim the same task simultaneously."

Teammate 啟動方式（誰被算作 teammate）：

> "To start a team, ask Claude for teammates. Claude launches a teammate when it calls the Agent tool with a `name` while agent teams are enabled, unless the call is a fork or passes `isolation` on the call itself."
> "While agent teams are enabled, a subagent that Claude names launches as a teammate."

Subagent definition 套用規則（teammate 自 subagent definition 生成時）：`tools`（限制工具集，in-process 額外加 SendMessage 與 TaskCreate/TaskGet/TaskList/TaskUpdate）、`model`、`disallowedTools`（in-process）、`effort`（in-process）、`autoCompactWindow`（in-process；v2.1.296+）、body（in-process＝附加到預設 system prompt；split-pane＝取代之）、`skills`（**不**套用）、`mcpServers`（僅 split-pane 套用）。subagent definition 須為專案／使用者／managed／plugin scope，且 in-process teammate 恢復時僅重新套用受信任資料夾內的 definition。

權限：

> "A new teammate starts with the lead's mode, including `bypassPermissions` mode… If the lead is in `dontAsk` mode, the teammate starts in Manual mode instead."
> "An in-process teammate runs under the lead's live allow and deny rules, so `--disallowedTools`, `--tools`, and `--allowedTools` all apply to it. For a split-pane teammate: `--disallowedTools` and `--tools` apply (v2.1.309+)；`--allowedTools` 不會傳入 split-pane teammate（須以 `--settings` 的 `permissions.allow` 預批）。"
> 「Teammate permission prompts appear in the lead session.」「In auto mode, the classifier treats relayed approval claims as untrusted input, and reviews `SendMessage` messages before delivery; a blocked message isn't delivered.」

Hooks 品質閘門：

> "`TeammateIdle`: runs when a teammate is about to go idle. Exit with code 2 to send feedback and keep the teammate working.
> `TaskCreated`: runs when a task is being created. Exit with code 2 to prevent creation and send feedback.
> `TaskCompleted`: runs when a task is being marked complete. Exit with code 2 to prevent completion and send feedback."

儲存位置與生命週期：

> "Each agent's mailbox is a JSON file at `~/.claude/teams/{team-name}/inboxes/{agent-name}.json`. Claude Code validates every entry when it reads a mailbox file. Entries that don't match the message format are reported as errors and removed from the file; the valid messages are still delivered."
> "Teams and tasks are stored locally under a session-derived name… **Team config**: `~/.claude/teams/{team-name}/config.json`（lead 正常結束時刪除）. **Task list**: `~/.claude/tasks/{team-name}/`（會話結束後保留）."
> "There is no project-level equivalent of the team config."

限制（原文列舉）：

> - "**No session resumption with in-process teammates**: `/resume` and `/rewind` do not restore in-process teammates."
> - "**Task status can lag**…"
> - "**Shutdown can be slow**…"
> - "**One team per session**… You can't create additional named teams or share a team across sessions."
> - "**No nested teams**: teammates cannot spawn their own teammates."
> - "**No background subagents from in-process teammates**… returns an error when a teammate spawns a subagent whose definition sets `background: true`."
> - "**Lead is fixed**: the main session is the lead for its lifetime."
> - "**No per-teammate permission modes at spawn**…"
> - "**Split panes require tmux or iTerm2**: the default in-process mode works in any terminal."

成本與快取：

> "Agent teams use significantly more tokens than a single session. Each teammate has its own context window…"
> "An in-process teammate's requests fall outside the main conversation's cache TTL bucket, so its cache holds for five minutes by default, including on a Claude subscription. To keep it for an hour, set `subagentPromptCacheTtl` to `1h`."

# 現況（ommd，2026-12-05 實測）

- crates 內無任何 team/mailbox/tasklist 實作；`CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS` 無任何處理（`grep -ri 'agent.teams\|EXPERIMENTAL_AGENT_TEAMS\|teammate' crates/` 無命中，docs 僅本檔與 REQ-128 帶到 teammates 字樣）。
- 無 teammate 一等公民概念；subagent（REQ-035）為單向委派、結果回傳，無雙向訊息、無共享任務清單、無 mailbox 檔案。
- 無 `SendMessage` 對 teammate 定址（REQ-140 處理跨會話 SendMessage，非同會話內 team 語意）。
- 無 split-pane teammate 顯示（REQ-154 為渲染；REQ-054 為 shell 層 worktree tmux，非 teammate 窗格）。
- ommd 自身的開發工作流以 herdr/tab 多 agent 編排為主，但該機制在產品內不存在。

# 使用者故事

作為以 ommd 執行大型多面向任務（平行 review、競爭假設除錯、跨層協調）的使用者，我希望能以一句自然語言要求 lead 派出多個 teammate 平行工作、彼此直接溝通、共享任務清單自我協調，並能隨時查看／介入任一 teammate，而不是把所有協調都壓在單一 context window。

# 功能需求 (FR)

## A. 啟用與範圍
- FR-158-01：env `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1`（亦可經 settings `env` 區塊設定）啟用 agent teams；未啟用時行為與現行完全一致。`-p`／Agent SDK 對等路徑不啟用 teammate 生成（named subagent 依普通 subagent 規則執行）。啟用狀態於啟動時顯示一次（實驗性標記）。
- FR-158-02：啟用後，Claude 以 `Agent` 工具帶 `name` 呼叫且非 fork、非帶 `isolation` 時，生成 teammate 而非 subagent；未啟用時行為不變。安靜失敗禁止：生成失敗必須回報，不得靜默降級為 subagent。
- FR-158-03：OQ-1～OQ-6 裁決前，本 REQ 僅作為對齊規格；任何實作須 PM 核准＋Lead 派工。

## B. teammate 生成與模型
- FR-158-04：模型選擇順序（先匹配者勝）：(1) spawn prompt 指定之模型；(2) subagent definition 的 `model`（`inherit`＝lead 模型）；(3) `CLAUDE_CODE_SUBAGENT_MODEL`（≠`inherit` 時）；(4) lead 當前模型。`CLAUDE_CODE_SUBAGENT_MODEL_FORCE=1` 時 (1)(2) 不適用。`teammateDefaultModel` 若存在於設定中，忽略之（CC v2.1.234 已移除）。
- FR-158-05：`availableModels` 白名單套用於 teammate：家族 alias 於 Anthropic API／Claude Platform on AWS 上代以該家族 allowlist 允許的最新版；其他受阻值（含代換不適用之 provider 或家族全不可用）→ 改用 lead 模型；若 `CLAUDE_CODE_SUBAGENT_MODEL` 亦受限，先試該模型再套相同規則。
- FR-158-06：teammate 的 model 與 fast mode 於生成時定案，會話中不變更。
- FR-158-07：teammate 為獨立會話：載入與一般會話相同的專案上下文（CLAUDE.md／MCP／skills）；`--setting-sources` 限制時同步套用；不繼承 lead 的對話歷史；取得 spawn prompt。

## C. 顯示與直接互動
- FR-158-08：in-process 模式（預設）：agent panel 以上下鍵選取、Enter 檢視並訊息、`x` 停止、Ctrl+T 切換任務清單；idle 30 秒後隱藏列、有新回合時恢復；閒置超過三個時折疊為單列計數（`N idle agents`），Enter 展開。
- FR-158-09：split-pane 模式：tmux 或 iTerm2 中每 teammate 一窗格；`teammateMode: auto|tmux|iterm2` 設定鍵；`--teammate-mode <mode>` 單會話旗標（不列入 `--help`）；`auto`＝tmux/iTerm2 內用分窗、否則 in-process；非 tmux/iTerm2 環境強制 tmux 模式時以獨立 tmux server 的 `claude-swarm` session 執行，並提示 `View teammates` 指令。
- FR-158-10：in-process teammate 檢視中：純文字與 skills 送交該 teammate；內建指令作用於 lead；`/compact`、`/clear`、`/rewind` 由此檢視觸發時須先確認（作用於 lead 對話）；`/model`、`/fast` 不作用於 teammate 並顯示原因通知。

## D. 通訊與任務清單
- FR-158-11：訊息自動送達；送達以寫入收件者 mailbox 檔案成功為準；寫入失敗（磁碟滿／目錄不可寫）→ 發送方收到錯誤、訊息不送出。mailbox 條目讀取時驗證格式；不合格條目報告錯誤並剔除，合格條目照送。
- FR-158-12：共享任務清單：pending／in progress／completed；可宣告相依，未完成前顯示 blocked；teammate 不得自認領 blocked 任務（lead／使用者仍可指派）；認領使用檔案鎖防止競爭。
- FR-158-13：任務工具可用時 teammate 可見並認領任務；無 Task 工具的 agent 以訊息協調（REQ-tools gate 依 REQ-031 工具可用性裁決）。
- FR-158-14：teammate 完成或 API 錯誤結束時自動通知 lead，含最終回答或錯誤文字；lead 或其他 teammate 在 teammate 等待重試時發訊息，使其立即重試而非等待退避。
- FR-158-15：teammate 名稱於生成時指定；任何 teammate 可按名互發訊息；未指定時 lead 自行命名。

## E. subagent definition 作為 teammate 出場設定
- FR-158-16：teammate 自 subagent definition 生成時套用：`tools`（in-process 額外加入 `SendMessage` 與 Task 工具四件組）、`model`、`disallowedTools`（in-process）、`effort`（in-process）、`autoCompactWindow`（in-process；v2.1.296+ 對應）、body（in-process＝附加；split-pane＝取代預設 system prompt）；**不套用** `skills`（teammate 從專案／使用者設定載入 skills）；`mcpServers` 僅 split-pane 套用。definition 來源限專案／使用者／managed／plugin scope。
- FR-158-17：in-process teammate 恢復（會話 resume 後被訊息喚起）時，僅重新套用受信任資料夾內的 definition；否則僅保留 in-process teammate 一律附帶的工具。

## F. 權限
- FR-158-18：teammate 以 lead 的權限模式啟動；lead 為 `dontAsk` 時 teammate 以 Manual 啟動。per-teammate spawn 時指定模式不支援。
- FR-158-19：in-process teammate 適用 lead 的即時 allow/deny 規則（`--allowedTools`/`--disallowedTools`/`--tools` 與 settings `permissions`）。split-pane teammate：`--disallowedTools`、`--tools` 傳入（v2.1.309+ 語意）；`--allowedTools` **不傳入**——預批須以 `--settings '{"permissions":{"allow":[...]}}'` 於 lead 啟動時設定。
- FR-158-20：teammate 的權限提示出現在 lead 會話，由 lead 端使用者裁決；auto 模式下 classifier 將他 agent 轉述之核准視為不可信輸入，並審查 `SendMessage`（含 shutdown request 等結構化訊息）後才交付；被擋訊息不送達。
- FR-158-21：Shift+Tab 可切換 teammate 模式（split-pane 於該窗格按；in-process 於檢視該 teammate 時按，下一個 turn 生效）；lead 處於 acceptEdits/auto/bypassPermissions 時，未切 Manual 的 teammate 維持該模式。

## G. hooks 品質閘門
- FR-158-22：`TeammateIdle`（teammate 即將 idle；exit 2＝回饋並續作）、`TaskCreated`（exit 2＝阻止建立）、`TaskCompleted`（exit 2＝阻止完成）三個 hook 事件；exit 2 的 stderr 作為回饋訊息回傳給模型。（與 REQ-137 `onFailure` 語意對齊，見開放問題 OQ-7。）

## H. 生命週期與儲存
- FR-158-23：team 為每會話一個、不可命名複用；lead 正常結束時刪除 `~/.claude/teams/{team-name}/`；任務清單 `~/.claude/tasks/{team-name}/` 保留（清理週期依 `cleanupPeriodDays`）。team config 含 runtime state（session IDs、tmux pane IDs），不得手改；無專案級 `.claude/teams/` 對應物。
- FR-158-24：mailbox 路徑 `~/.claude/teams/{team-name}/inboxes/{agent-name}.json`；讀取時驗證條目 schema；不合格＝報錯＋剔除、合格照送；寫入失敗→發送方收錯、訊息不送達。
- FR-158-25：teammate 完成當前請求後關閉；關閉可能延遲（完成中的工具呼叫不中斷）。lead 結束時未關閉的 tmux teammate 殘留於 `claude-swarm-<lead-pid>` session，文件須給出復原步驟（對齊 CC 文件：列 `$TMUX_TMPDIR/tmux-$(id -u)/` 找 socket → 確認 lead 已退出 → `tmux -L claude-swarm-<pid> kill-session -t claude-swarm`）。
- FR-158-26：禁止巢狀 team（teammate 不可再生成 team）；一會話恰一個 team；lead 固定為主會話，不可轉讓。
- FR-158-27：in-process teammate 不支援 resume/rewind 還原（`/resume`、`/rewind` 不還原）；resume 後 lead 嘗試聯絡不存在的 teammate 時應提示改為重新生成。
- FR-158-28：in-process teammate 不得生成 `background: true` 的 subagent（回傳錯誤）；`run_in_background: true` 亦以錯誤或前景執行處理。背景 subagent 僅主會話可起。
- FR-158-29：teammate 的快取計入 non-main-conversation TTL 桶（預設 5m，含訂閱用戶）；`subagentPromptCacheTtl: "1h"` 可延長（API 1h 寫入費率較高）。與 REQ-156 TTL 分桶一致。

# 非功能需求 (NFR)

- NFR-158-01：實驗性：所有使用者可見字串標明 experimental；預設關閉；開啟後行為可隨 CC 對齊調整。
- NFR-158-02：失敗隔離：單一 teammate 崩潰／API 錯誤／關閉緩慢，不得損毀 lead 或其他 teammate 的會話與任務狀態；mailbox 損毀條目僅剔除自身。
- NFR-158-03：token 成本可觀測：各 teammate 用量須在 `/cost`／`/usage` 可合計（REQ-081 對應接線），並於文件標示「token 隨 teammate 數線性成長」。
- NFR-158-04：安全：teammate 繼承 lead 權限模式（FR-158-18）為預設不得放寬；`bypassPermissions` 傳播須於啟用提示中明示。
- NFR-158-05：不引入專案級 team 設定檔（對齊 CC：無 `.claude/teams/teams.json`），避免供應鏈式注入面。
- NFR-158-06：與既有 REQ 相容：REQ-031（usage）、REQ-035/084（subagent/agent view）、REQ-140（跨會話訊息）、REQ-153（權限）、REQ-156（cache 分桶）、REQ-137（hook onFailure）。

# 驗收條件（可測試）

- AC-158-01：未設 `CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=1` 時，`Agent` 帶 `name` 呼叫行為與未啟用時一致（不產生 team、不建 team 目錄）。
- AC-158-02：啟用後請求「Spawn two teammates…」→ lead 生成兩 teammate；agent 面板（或等價 UI）可見兩列；`~/.claude/teams/{team}/config.json` 與 `inboxes/` 建立；主會話正常結束後 team 目錄刪除、tasks 目錄保留。
- AC-158-03：`-p` 模式下相同請求不生成 teammate（named subagent 依普通規則執行）。
- AC-158-04：spawn prompt 指定模型 > subagent definition `model` > `CLAUDE_CODE_SUBAGENT_MODEL` > lead 模型，四層各一測例；`_FORCE=1` 下第 1、2 層被忽略。
- AC-158-05：`availableModels` 排除某 alias → teammate 改以 lead 模型執行；排除 lead 模型本身 → 依 FR-158-05 規則降級。
- AC-158-06：A、B 兩 teammate；A 傳訊給 B，B 未操作即收到（自動送達）；A 停止後 B 完成時 A 收到含最終回答的 idle 通知。
- AC-158-07：共享任務清單：建立相依任務（B 依賴 A）→ B 顯示 blocked；A 未完成前 B 自認領失敗；A 完成後 B 自動可認領；檔案鎖下並發認領只有一個成功（以壓力測試驗證無重複認領）。
- AC-158-08：split-pane（若環境有 tmux）：`teammateMode=auto` 且於 tmux 內啟動 → 每 teammate 一窗格；pane 內輸入直達該 teammate；`--teammate-mode` 覆蓋設定；非 tmux/iTerm2 環境 `auto` 落 in-process。
- AC-158-09：權限：lead 為 acceptEdits，teammate 編輯檔案不再詢問；lead 為 dontAsk → teammate 以 Manual 啟動；split-pane teammate 不繼承 `--allowedTools`（以 settings `permissions.allow` 啟動 lead 才預批）。
- AC-158-10：`TeammateIdle` exit 2 → teammate 繼續工作並收到 stderr 作為回饋；`TaskCompleted` exit 2 → 任務不轉 completed。
- AC-158-11：成本：`/usage` 合計含各 teammate 用量；teammate 請求之 cache 桶為 5m（`subagentPromptCacheTtl` 未設時）。
- AC-158-12：停止殘留：lead 異常結束後依 FR-158-25 步驟可清理 `claude-swarm-*` session；文件含該步驟。
- AC-158-13：巢狀禁止：teammate 內要求再 spawn teammate → 拒絕並說明；一會話第二個 team 請求 → 拒絕。
- AC-158-14：mailbox 注入一筆非法 JSON 條目 → 讀取時報錯、剔除該條目、合法訊息照常送達。
- AC-158-15：`CLAUDE_CODE_EXPERIMENTAL_AGENT_TEAMS=0` 於設定檔覆寫環境變數時，team 功能關閉且現有 session 不殘留 team 狀態。

# 開放問題

- OQ-1：ommd 的對應 UI 承載面——in-process agent 面板（REQ-154 渲染層如何擴充）與 split-pane（ommd 是否支援 tmux/iTerm2 分窗；REQ-054 僅 shell 層 tmux）。若無 split-pane，則 FR-158-09 僅 in-process 可驗收。
- OQ-2：實驗性功能是否納入 ommd 產品線、里程碑歸屬（M3？），以及是否需要 `--experimental-agent-teams` 正式旗標而非僅 env。
- OQ-3：ommd 的 subagent（REQ-035）與 teammate 的邊界：是否以同一 spawn 路徑加 `name` 分支實作？teammate 的 definition 套用規則（FR-158-16）是否與 REQ-035 現行工具集計算一致？
- OQ-4：權限模型（REQ-153）中的 `dontAsk`／`auto` 在 teammate 情境的對應；現行 ommd 權限模式是否已完整支援這些模式（REQ-153 裁決範圍）。
- OQ-5：mailbox 與任務清單的儲存位置是否沿用 `~/.claude/teams/`（含與 CC 共用目錄造成的行為交互），或 ommd 專屬目錄。
- OQ-6：跨會話 team（不可能：one team per session）與跨機 team（超出範圍）於 ommd 的定位說明。
- OQ-7：TeammateIdle/TaskCreated/TaskCompleted 與 REQ-137（`onFailure: "block"`）的語意整併——兩者都是「exit 2 阻止」模式，是否統一實作出口。
- OQ-8：無 Task 工具時的降級（FR-158-13）——ommd 現行工具集是否含 TaskCreate 等；若無，agent teams 是否需先行補 Task 工具 REQ。
- OQ-9：成本呈現（FR-158-03/NFR-158-03）：ommd 目前無 team 概念，`/usage` 是否需分 teammate 顯示，或沿用 REQ-081 聚合。
- OQ-10：fork 子代理與 `isolation` 呼叫排除於 teammate 之外（FR-158-02）——ommd 是否已有 isolation 概念（REQ-084 agent view／worktree），需明確對映。

# 依賴

- REQ-035（Agent 工具／subagent）、REQ-084（agent view）、REQ-071（forward-subagent-text）、REQ-140（cross-session messaging，SendMessage 語意共用）
- REQ-031（usage 鏈路）、REQ-076（statusline）、REQ-081（`/usage`）、REQ-076/031 缺省≠0 原則
- REQ-036/062（背景任務，FR-158-28 對應）、REQ-154（in-process 渲染）、REQ-054（tmux）
- REQ-153（權限模型）、REQ-128（denyInsteadOfPrompting）、REQ-137（hook exit-2 語意）、REQ-156（cache TTL 桶）、REQ-155（前綴穩定）
- REQ-126（slash 參數補全，不直接相關，列出以避免重工）

# 里程碑

**M3（實驗性）**。前置：PM 裁決（OQ-1／OQ-2 為紅線；OQ-3～OQ-10 可隨實作收斂）；建議與 REQ-035/084 同批評估。未經 PM 核准不得實作。
