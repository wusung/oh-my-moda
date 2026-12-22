# 功能描述

為 ommd 引入 dynamic workflows：由 Claude 撰寫、runtime 執行的 JavaScript 編排腳本，fan-out 數十至數百個 subagent 完成大規模任務（全庫審計、批次遷移、交叉驗證研究）。腳本決定流程、分支與中間結果，主會話 context 僅保留最終答案；完成前 session 保持可回應。

背景：Claude Code 之「workflow」與 subagent／skill／agent teams 並列的第四種編排模式——plan 由程式碼持有而非模型逐回合決定。ommd 目前無對應能力；README 總表已於 2026-12-05（c419d63）新增本功能列（狀態：未實作）。

**PM 裁決（2026-12-05，SA-160，handoff/SA-160-pm-ruling.md）：條件式核准立項（M3，實驗性），納入產品線。`/deep-research` bundled workflow 一期不納入（bundled 機制保留、一期為空）。排程不得早於 REQ-158 開工實作，且不得早於 REQ-035；與 REQ-158 同批設計、分批實作。**

# 來源（官方文件逐字引用，2026-12-05 讀取）

來源：https://code.claude.com/docs/en/workflows.md

## 與其他編排模式的差異（原文表格）

| | Subagents | Skills | Agent teams | Workflows |
| :- | :- | :- | :- | :- |
| What it is | A worker Claude spawns | Instructions Claude follows | A lead agent supervising peer sessions | A script the runtime executes |
| Who decides what runs next | Claude, turn by turn | Claude, following the prompt | The lead agent, turn by turn | The script |
| Where intermediate results live | Claude's context window | Claude's context window | A shared task list | Script variables |
| What's repeatable | The worker definition | The instructions | The team definition | The orchestration itself |
| Scale | A few delegated tasks per turn | Same as subagents | A handful of long-running peers | Dozens to hundreds of agents per run |

## 啟用與觸發

> "Dynamic workflows are available on all paid plans, with Anthropic API access, and on Amazon Bedrock, Google Cloud's Agent Platform, and Microsoft Foundry. On Pro, turn them on from the Dynamic workflows row in `/config`."

> "include the keyword `ultracode` in your prompt… Asking in your own words, for example 'use a workflow' or 'run a workflow', also works"
> "The keyword is an opt-in only in a prompt you type yourself… It doesn't start a workflow when it reaches the session another way: a prompt passed with `-p`; a prompt an Agent SDK application sends without stamping it as human input; a scheduled task prompt; a webhook payload or pull request comment relayed into the conversation"

> "`/effort ultracode` lasts for the current session; to have every session start with it, set the `ultracode` setting."（`--effort ultracode` 同時將 effort 設為 xhigh；v2.1.284 前語意不同。）

> "To turn off: `/config` toggle；`\"disableWorkflows\": true` in settings；`CLAUDE_CODE_DISABLE_WORKFLOWS=1`。When workflows are disabled: the `/workflows` progress view, the workflow commands, and the `/workflow-authoring` skill are unavailable; the `ultracode` keyword no longer triggers a run, and the Ultracode toggle is removed from `/effort`." managed settings 可強制關閉。

## 執行語意

> "The workflow runtime executes the script in an isolated environment, separate from your conversation. Intermediate results stay in script variables instead of landing in Claude's context."

> "Claude can start a workflow only from a script file the session is already allowed to read. To run a script kept outside your working directory, add its directory with `/add-dir` or a Read allow rule first."

> "In [auto mode], the prompt your script passes to `agent()` doesn't count as a request from you when the classifier reviews that subagent's actions, because Claude Code marks it as text the script computed."

## 執行時限制（原文表格）

- 預設最多 16 個並行 agent（CPU 較少時更少）；`CLAUDE_CODE_WORKFLOW_MAX_CONCURRENT_AGENTS` 可調 1–256（v2.1.269+）
- 單一 `parallel()`／`pipeline()` 最多 4,096 項（超出直接報錯，不靜默截斷）
- 每 run 最多 1,000 次 `agent()` 呼叫
- 無 mid-run 使用者輸入；腳本本身無檔案／shell 存取（agent 才有）；`import()` 失敗；`Date.now()`／`Math.random()`／無參數 `new Date()` 於腳本內 throw
- 同 run 內共享 prompt-cache 前綴的 agent 錯開啟動（預設 5 秒 stagger）；`CLAUDE_CODE_WORKFLOW_PREFIX_STAGGER_MS` 可調（`0` 停用）；workflow agent 的請求不在主會話 TTL 桶，預設 5 分鐘（可經 `subagentPromptCacheTtl: "1h"` 延長）

## 核准與權限

> "Auto：first launch only. Any Yes records consent in your user settings… Skipped entirely when ultracode is on. / Manual, accept edits: Every run, unless you've selected Yes, and don't ask again for that workflow in this project. / Bypass permissions: Claude Code doesn't prompt you."
> "In `claude -p` and the Agent SDK, the Workflow tool call goes through the same permission evaluation… add `Workflow` to your allow rules, or `Workflow(<name>)` to approve one saved workflow by name"（auto classifier、bypass、PreToolUse hook `allow`、permission-prompt-tool／canUseTool 亦可）
> `Ctrl+G` 開啟腳本於編輯器；`Tab` 為核准加註。不接受核准時可選 View raw script／No。

## 進度與控制

> "Run `/workflows` at any time to list running and completed workflows"；按鍵：`↑↓` 選取、`Enter`/`→` 下鑽、`Esc`/`←` 返回、`j`/`k` 捲動、`f` 過濾、`p` 暫停／繼續、`x` 停止（run 或選中 agent）、`r` 重啟選中 agent、`s` 儲存為 command。
> 任務列一行進度摘要；超過 25 個 agent 或預估超過 150 萬 tokens 顯示 `Large workflow` 警告（僅警告；ultracode 開啟時與自訂 size guideline 時不顯示／以新閾值取代）。
> `workflowSizeGuideline`: `unrestricted`／`small`（<5）／`medium`（<10，預設）／`large`（<50）；Pro 方案預設 small（v2.1.271+）；`/config workflowSizeGuideline=<v>` 或 settings 鍵。

## 失敗與續跑

> stalled agent 自動重啟（≤5 次；`stallMs` per-call 可覆寫；`CLAUDE_ASYNC_AGENT_STALL_TIMEOUT_MS` 全域；`(retry N)` 標記）。
> "Resume：completed agents 回放保存結果；failed agent 及其後續全部重跑；腳本編輯後，第一個 prompt 不同的 agent 起全部重跑。"
> 使用額度用盡 → run 暫停（不 failed），重置後自動繼續（v2.1.271+／Desktop 2.1.319+；僅互動式會話；需 `autoContinueAtUsageLimit`；上限 24h；最多等待兩次）。（CC 原文，ommd 不適用）
> session 結束 → 不再自動繼續；`claude --resume` 後請 Claude 重新 launch，completed agents 回放保存結果；找不到保存結果 → `nothing to resume` 錯誤。

> **裁決註記（OQ-B7）**：上述「使用額度用盡 → 暫停續跑」語意**不納入 ommd**。ommd 無 claude.ai 用量體系；usage／quota 類錯誤一律視為 API 錯誤（fail fast，agent 標記 failed，run 依 resume 語意處理）。`autoContinueAtUsageLimit`、24h 上限、最多兩次等待，一律不實作。

## 儲存與分發

> "`.claude/workflows/`（專案，離 cwd 往 repo root 最近存在者優先；同名時專案優先）與 `~/.claude/workflows/`（個人；`CLAUDE_CONFIG_DIR` 時在其下 `workflows/`）。外掛置於 plugin root `workflows/` 或 manifest `workflows` 欄位，名稱 `plugin:name`。"
> "`s` 鍵儲存；專案位置拒絕寫入 symlink（`.claude`、`.claude/workflows`、目標檔），個人位置僅拒絕目標檔本身 symlink。"
> "Workflow script 結構：`export const meta = { name, description }` 必須是第一個陳述且為純字面量（否則 `/name` 不出現於 autocomplete）；主體可用 `agent()`／`pipeline()`／`parallel()`／`phase()`／`log()`／`args` 全域；`meta.phases` 需與 `phase()` 標題一一對應。"
> "Saved workflow 以 `args` 全域接收輸入；省略時為 `undefined`；未列 `meta.phases` 亦可。"
> `agent()` 解析為 `null`（被停止或不可恢復 API 錯誤）；schema 參數 → 先驗證再啟動；矛盾 schema（如 required vs additionalProperties:false）直接失敗；驗證失敗最多重試 5 次（`MAX_STRUCTURED_OUTPUT_RETRIES`）。

> **裁決註記（OQ-A5）**：ommd 個人級儲存不使用 `~/.claude/workflows/`，改用 **ommd config 根下 `workflows/`**（與 ommd config dir 解析一致，REQ-011 為準；`CLAUDE_CONFIG_DIR` 等價物有效時於其下 `workflows/`）。專案級維持 `.claude/workflows/`。plugin `workflows/` 分發列二期（FR-160-19）。

# 現況（ommd，2026-12-05 實測）

- crates 內無 workflow runtime、`/workflows` 檢視、`workflowSizeGuideline`、`ultracode`、`/deep-research`；`grep -ri 'workflow\|ultracode' crates/ docs/` 無 ommd 端實作命中。
- ommd 無 JS 腳本執行沙箱；ommd 亦無「腳本編排」層級的任務分解（現有 REQ-035 subagent 為單次委派）。
- 與 REQ-158（agent teams）互補：teams＝模型逐回合指揮同儕會話；workflows＝程式碼決定流程與分支。兩者共用 spawn 基礎設施與 usage 記帳層，須同批設計、分批實作。
- SA 查證（2026-12-05）：repo 內 REQ-110 為 `/code-review` 的 REVIEW.md 支援（REQ-110-code-review-review-md.md），**非** effort 控制；effort 機制載體為 REQ-086-effort-level.md（`/effort`、`CLAUDE_CODE_EFFORT_LEVEL`、`effortLevel`、FR-086-07 `ultracode` 獨立設定），另有 REQ-028（`--effort` 基礎旗標）、REQ-126（slash command Tab 補全）。

# 使用者故事

作為需要大規模可重複編排（全庫審計、批次遷移、交叉驗證研究）的使用者，我希望 ommd 能依我的描述生成一支可檢視、可重跑的編排腳本，在背景以數十個 subagent 執行並給我一份可驗證的最終結果，而不必佔用主會話 context。

# 功能需求 (FR)

## A. 啟用面
- FR-160-01：新增 `disableWorkflows`（settings，預設 false）與 env `CLAUDE_CODE_DISABLE_WORKFLOWS=1`；disabled 時：`/workflows` 與 workflow 指令不可用、`ultracode` 關鍵字不觸發、`/effort` 不顯示 Ultracode 切換、in-progress run 繼續。（PM 裁決 OQ-A1：啟用面照抄 CC，不新增 ommd 專屬語意。）
- FR-160-02：`/config` 增加「Dynamic workflows」開關與 `workflowSizeGuideline`（`unrestricted|small|medium|large`；預設 medium；Pro 語意下 small）。`workflowSizeGuideline` settings 值優先於 `/config`，存在時 `/config` 列隱藏。（同上，照抄 CC。）
- FR-160-03（紅線）：`ultracode` 關鍵字僅在「使用者親打」的 prompt 生效（互動輸入、IDE 面板、Remote Control、`origin:{kind:"human"}` 的 Agent SDK 輸入）；`-p`、未標記 input 的 SDK、排程任務、webhook／PR 評論轉發皆不觸發。Backtick 包覆、`Alt/Option+W`、word-boundary Backspace 可抑制；`/config` 可整體關閉（`workflowKeywordTriggerEnabled`）。驗收與實作不得放寬。
- FR-160-04：一期僅交付 `ultracode` 關鍵字觸發＋`ultracode` settings 鍵（`"ultracode": true`，每個 session 預設開啟，隱含 xhigh）。**`/effort ultracode`、`--effort ultracode`、`/effort` 的 Ultracode Tab 切換延後**，隨 effort 機制落地（REQ-086；併入其範圍或由 REQ-086 完成後補接）後交付；REQ-126 僅涉補全、非載體。REQ-110 經查為 `/code-review` REVIEW.md 需求，與 effort 無關。

## B. 觸發與審批
- FR-160-05：審批依 permission mode：auto＝首次啟動提示一次（核准記入 user settings；ultracode 開啟時跳過）；manual/acceptEdits＝每次提示（除非該 workflow 在此專案選過 don't-ask-again）；bypassPermissions＝不提示；`-p`／SDK＝走 permission evaluation（`Workflow`／`Workflow(<name>)` allow 規則、auto classifier、PreToolUse `allow`、permission-prompt-tool／canUseTool）；plan mode 下 hook `allow` 不足（需 permission rule 或 host 核准）。（PM 裁決 OQ-A2：照抄 CC 語意，不依 moda 調整；審批為本機 permission 系統，與端點無關。）
- FR-160-06：審批提示提供：Yes / Yes＋don't-ask-again（限 bundled／saved／plugin 具名 workflow）/ View raw script / No；`Ctrl+G` 編輯器開啟腳本；`Tab` 加註解。
- FR-160-07（紅線）：腳本須位於會話有讀取權之路徑（工作目錄內或 `/add-dir` ∪ Read allow 規則涵蓋）；否則不得啟動。

## C. 執行時
- FR-160-08：腳本為純 JS（含 top-level await）；`import()` 於解析期失敗；`Date.now()`／`Math.random()`／無參數 `new Date()` 於腳本內 throw（改經 `args` 傳入時間）。**引擎：嵌入式 JS 引擎，不嵌 Node、不 spawn `node` 外部程序**（ommd 為單一靜態 binary，不得新增外部 runtime 依賴）；首選 QuickJS 系（如 `rquickjs`），若 top-level await 等語意支援不足退至 `boa_engine`；純 JS 子集、無 Node API、無 fs/net 內建。runtime 選型由 Lead 技術裁決，PM 不鎖 crate；設計 spike 須驗證 tLA／async 語意（見派工前置）。
- FR-160-09：`export const meta = { name, description }` 為第一陳述且為純字面量；否則自 `/` autocomplete 移除。`meta.phases[].title` 必須與 `phase()` 參數一致（不一致 → progress 顯示為獨立群組）。
- FR-160-10：內建全域：`agent()`、`parallel()`、`pipeline()`、`phase()`、`log()`、`args`；`agent()` 可帶 `{schema, stallMs, label, model, ...}`；schema 先於啟動驗證，`required` vs `additionalProperties:false` 矛盾直接報錯；輸出驗證失敗最多重試 5 次（可 `MAX_STRUCTURED_OUTPUT_RETRIES` 調整）。**schema 驗證、1,000 次上限、4,096 項上限、5 次重試等強制語意見 FR-160-11，由 ommd 側強制執行，不依賴 JS 引擎。**
- FR-160-11（紅線）：限額：並行 ≤16（預設；`CLAUDE_CODE_WORKFLOW_MAX_CONCURRENT_AGENTS` 1–256；CPU 不足時自動下修）；`parallel()`/`pipeline()` 單次 ≤4,096 項（超出 → 明確錯誤）；單 run `agent()` 呼叫 ≤1,000；同 run 內同前綴 agent 以 5s stagger 啟動（`CLAUDE_CODE_WORKFLOW_PREFIX_STAGGER_MS`，`0` 停用）；workflow agent 的 cache TTL 走 subagent 桶（預設 5m，`subagentPromptCacheTtl:"1h"` 可延長）。以上為硬需求，不得降級為純建議。
- FR-160-12：無 mid-run 使用者輸入；腳本不觸碰 FS／shell（僅 agent 可）；`agent()` 回傳 `null`＝被停止或不可恢復錯誤；workflow 內 `null` 不拋錯（由腳本決定 `.filter(Boolean)` 等）。
- FR-160-13：run 中斷續跑：completed agents 回放保存結果；腳本改動→自第一個 prompt 不同之 agent 起重跑；failed agent 及其後續重跑；stalled agent 自動重啟 ≤5 次（`stallMs` 覆寫；`CLAUDE_ASYNC_AGENT_STALL_TIMEOUT_MS` 全域）。**usage／quota 類錯誤一律視為 API 錯誤（fail fast）**：該 agent 標記 failed，run 依 resume 語意處理；**不實作** `autoContinueAtUsageLimit`、24h 等待上限、最多兩次等待；文件明示「ommd 無 claude.ai 用量體系，限額錯誤等同一般 API 錯誤」。暫時性錯誤不在此列：`agent()` 的模型請求套用 REQ-168 B 節的預設重試（FR-168-25），只有可辨識的額度錯誤（FR-168-20）不重試，無法辨識的 429 視為暫時性錯誤（PM 裁決 2026-12-22）。
- FR-160-14：session 結束／`Exit and stop tasks` → run 不自動續；`--resume` 後由 Claude 重新 launch（completed 回放；`nothing to resume` 時明確報錯）。
- FR-160-15：成本：每 agent 用量計入 `/usage`；>25 agents 或預估 >1.5M tokens → `Large workflow` 警告（advisory；`ultracode` 開啟或自訂 size 時依新閾值或隱藏）；size guideline（25／small<5／medium<10／large<50）僅為建議值不硬限制。

## D. 進度 UI 與控制
- FR-160-16：`/workflows` 列出 running/completed runs（單一 run 直接開啟）；按鍵如 CC：`↑↓` 選取、`Enter/→` 下鑽、`Esc/←` 返回、`j/k` 捲動、`f` 狀態過濾、`p` 暫停／繼續、`x` 停止（run 或選中 agent；停止後程序仍在跑者再按一次重送信號）、`r` 重啟該 agent、`s` 儲存為 command。**依賴 REQ-154 渲染層；與 SA-158 in-process 面板同一承載層、樣式一致；REQ-154 未落地前，FR-160-01～15、18～21 可先行，本 FR 隨 REQ-154 落地驗收。**
- FR-160-17：task panel 一行進度摘要（agents 數、當前 phase）；agent 詳情顯示 prompt／近期 tool calls／結果／其 task list。（同上，隨 REQ-154 驗收。）

## E. 儲存與分發
- FR-160-18：`s` 鍵儲存：project 位置＝自 cwd 往上最近既有 `.claude/workflows/`（否則 repo root）；**個人位置＝ommd config 根下 `workflows/`**（config dir 解析依 REQ-011；`CLAUDE_CONFIG_DIR` 等價物有效時於其下 `workflows/`）；同名時 project 優先；symlink 規則：project 位置拒絕 `.claude`／`.claude/workflows`／目標檔為 symlink，個人位置僅拒絕目標檔；`$` 前導路徑解析與顯示於對話框。**不使用 CC 的 `~/.claude/workflows/`。**
- FR-160-19：plugin 分發：plugin root `workflows/` 或 manifest `workflows` 欄位；`/plugin-name:wf-name` 命名空間。**一期不實作，列二期（PM 裁決 OQ-B4）。**
- FR-160-20：`args` 全域傳入參數（省略＝`undefined`）；`/<name>` 執行已存 workflow；修改後需 reload（對應 ommd 的 command 重載機制）後生效。`/workflow-authoring` 對應 **ommd 使用者指南（docs，隨功能落地撰寫），不做 bundled skill**（PM 裁決 OQ-B5）。

## F. 模型選擇
- FR-160-21：workflow agent 的模型選擇序同 subagent（spawn prompt 指定 → definition `model` → `CLAUDE_CODE_SUBAGENT_MODEL`≠inherit → session 模型）；腳本內 stage 指定之 model 視同 per-invocation；`availableModels` 白名單以同一 substitution 規則套用。**與 REQ-158（agent teams）模型選擇序同序（REQ-158 之 spawn→definition→env→lead 模型）。**

# 非功能需求 (NFR)

- NFR-160-01（紅線）：腳本執行於隔離環境，不共享主會話 context；腳本內禁止 fs/shell（僅 agent 可觸碰）；**純 JS 子集、無 Node API；嵌入式引擎（QuickJS 系優先、`boa_engine` 備選），不嵌 Node、不 spawn `node`；無論引擎為何，FR-160-10／11 之驗證與上限由 ommd 側強制**。
- NFR-160-02：失敗可界定：單 agent 終止／重啟不腐蝕 run 狀態；`null` 傳播由腳本顯式處理。
- NFR-160-03：可稽核：`/workflows` 詳情含每 agent 的 prompt／tool calls／結果；`/usage` 含彙總 token。
- NFR-160-04：成本護欄：agent 上限（16/256）、`agent()` 總數上限 1,000、單 call 4,096 項上限、Large workflow 警告——四者皆為硬性或顯著可見，不得靜默超額。
- NFR-160-05（驗收紅線）：相容性：與 REQ-158（agent teams）邊界清楚——workflow 不生成 teammate、不寫 mailbox、不動 `~/.claude/teams|tasks/`；workflow `agent()` 與 subagent 同一 spawn 核心、不同 context（無主會話歷史、腳本提供 prompt）；共用 usage 記帳層（`/usage` session totals 含 workflow agents）。

# 驗收條件（可測試）

- AC-160-01：預設啟用；`disableWorkflows=true` 後 `/workflows`、workflow 指令、ultracode 關鍵字皆失效；in-progress run 不中斷。
- AC-160-02：prompt 含 `ultracode`（親打）→ 觸發 workflow 草擬；`-p` 同樣字串不觸發；backtick 包覆不觸發；`workflowKeywordTriggerEnabled=false` 全部不觸發。
- AC-160-03：`ultracode` setting 開啟後每個 substantive task 自動產生 workflow；setting 關閉後恢復；`/config` 列與 settings 鍵一致（settings 存在時 `/config` 列隱藏）。**（`/effort ultracode` 與 `/effort` Tab 切換之驗收隨 REQ-086 落地，本 AC 不含。）**
- AC-160-04：審批模式矩陣：auto（首次提示、記住於 user settings；ultracode 下不提示）／manual（每次提示）／bypass（不提示）／`-p`＋`Workflow(name)` allow（放行）／plan mode＋僅 hook allow（不放行）。
- AC-160-05：執行一個 fan-out 3 個 agent 的 saved workflow（`.claude/workflows/t.js`）：`/t` 可執行；`args` 傳入並讀到；`s` 鍵儲存 dialog 顯示正確路徑；symlink 目標時拒絕並報錯。
- AC-160-06：runtime 限制：單 `parallel()` 4,097 項 → 明確錯誤；`import()` → parse-time 錯誤；腳本內 `Date.now()` → 執行期錯誤且 message 指明原因。
- AC-160-07：stalled agent：以 hang 的 mock agent 驗證自動重啟（`(retry 1)` 標記）與 6 次後 `agent()` 拋出（`agent stalled on all 6 attempts`）；`stallMs` 覆寫生效。
- AC-160-08：resume：停止 run 後重 launch → completed agents 回放、failed agent 起重跑；編輯腳本後重 launch → 第一個 prompt 不同之 agent 起全部重跑；無保存結果 → `nothing to resume`。
- AC-160-09：usage/quota 類錯誤（注入 mock）→ 該 agent 標記 failed、run 依 resume 語意處理；**不進入 paused 狀態、無自動等待續跑**；文件明示 ommd 無此語意（FR-160-13）。
- AC-160-10：`/usage` 計入各 agent tokens；超過 25 agents 顯示 Large workflow 警告；ultracode 下不顯示。
- AC-160-11：agent teams 併存測試：workflow 執行中 `ommd agents`（或對應 UI）不出現 workflow agents 為 teammate；`~/.claude/teams/` 不新增項目。
- AC-160-12：個人級儲存路徑：`s` 鍵儲存至個人位置時，路徑為 ommd config 根下 `workflows/`（`CLAUDE_CONFIG_DIR` 等價物有效時於其下 `workflows/`），不寫入 `~/.claude/workflows/`；專案級仍為自 cwd 往上最近 `.claude/workflows/`。

# 開放問題（2026-12-05 PM 裁決，handoff/SA-160-pm-ruling.md，全數結案）

- OQ-1（handoff OQ-A1，產品路線）→ **結案：納入產品線，M3 實驗性**；啟用面照抄 CC（FR-160-01/02），不新增 ommd 專屬語意；`ultracode` 僅人類親打。
- OQ-2（OQ-B2，JS runtime）→ **結案：不嵌 Node、不 spawn node**；嵌入式 JS 引擎（首選 QuickJS 系如 `rquickjs`，tLA 等語意不足則退 `boa_engine`）；純 JS 子集、無 Node API、無 fs/net 內建；選型由 Lead 技術裁決（PM 不鎖 crate），但「不引入 Node 依賴」為硬約束；schema 驗證／1,000 次／4,096 項／5 次重試由 ommd 側強制。
- OQ-3（OQ-A4/OQ-B3，`/deep-research`）→ **結案：一期不納入**；bundled workflow 機制保留、一期 bundled 內容為空；使用者自建 workflow 為一期範圍；`/workflow-authoring` 不做 bundled skill。
- OQ-4（OQ-A5/OQ-B4，儲存位置／plugin 分發）→ **結案**：個人級＝ommd config 根下 `workflows/`（REQ-011 解析；`CLAUDE_CONFIG_DIR` 等價物有效時於其下 `workflows/`）；專案級 `.claude/workflows/` 不變；symlink 規則不變；plugin `workflows/` 分發**一期不實作，列二期**。
- OQ-5（OQ-B5，`/workflow-authoring` 歸屬）→ **結案**：ommd 使用者指南（docs，隨功能落地撰寫）；不做 bundled skill。
- OQ-6（OQ-B6，共用 spawn／usage 路徑）→ **結案**：workflow `agent()` 與 subagent 同一 spawn 核心、不同 context（無主會話歷史、腳本提供 prompt）；與 REQ-158 teammate 共用 spawn 基礎設施與 usage 記帳層（`/usage` session totals 含 workflow agents）；workflow agent **非** teammate，不生成 `~/.claude/teams|tasks/` 項目（NFR-160-05 驗收紅線）；模型選擇序與 REQ-158 同序。
- OQ-7（OQ-B7，usage-limit pause）→ **結案：不實作 pause-wait-resume**；usage/quota 類錯誤視為 API 錯誤（fail fast），agent failed，run 依 resume 語意；`autoContinueAtUsageLimit`／24h／兩次等待全部不實作；文件明示「ommd 無此語意，限額錯誤等同一般 API 錯誤」（FR-160-13）。
- OQ-8（OQ-B8，`ultracode`／`/effort ultracode` 介面）→ **結案**：`/effort ultracode` 隨 effort 機制（REQ-086）落地後交付（含 `--effort ultracode`、`/effort` Tab 切換、隱含 xhigh）；**REQ-110 經 SA 查證為 `/code-review` REVIEW.md 需求（REQ-110-code-review-review-md.md），非 effort 控制載體；effort 載體為 REQ-086（FR-086-07）**。一期僅交付 `ultracode` 關鍵字觸發＋`ultracode` setting＋`disableWorkflows`／`workflowSizeGuideline`（FR-160-01/02/04）。REQ-126 僅涉 Tab 補全，非 effort 載體。

handoff 版紅線（OQ-A2 審批矩陣照抄 CC、OQ-A3 REQ-154 承載 `/workflows` UI）已納入 FR-160-05/06 與 FR-160-16/17，無殘留開放項。SA-159 之 `/ship`／`/steward`／computer-use 不納入裁決不影響本 REQ。

# 依賴

- 硬依賴：REQ-035（spawn 基礎設施）；REQ-158（同批設計對齊）；REQ-081（usage 歸帳）；REQ-011（settings：`disableWorkflows`／`workflowSizeGuideline`／`ultracode` 鍵）。
- 其餘：REQ-086（effort 載體；`/effort ultracode` 延後至其落地）、REQ-126（補全，非載體）、REQ-137（hook exit-2，stalled/failed 通知可複用）、REQ-156（cache TTL 桶 FR-160-11）、REQ-029/085（模型別名／ultracode 對應）、REQ-154（UI 承載 FR-160-16/17）、REQ-084（agent view，併行不阻塞）。
- REQ-110 與本 REQ 無依賴關係（code-review／REVIEW.md）。

# 里程碑

**M3（實驗性）**。PM 裁決（2026-12-05，SA-160）：條件式核准立項；納入產品線；**排程不得早於 REQ-158 開工實作，亦不得早於 REQ-035；與 REQ-158 同批設計、分批實作（REQ-158 先）**；可並行設計與 runtime spike。建議順序 REQ-035 → REQ-158 → REQ-160；Lead 裁量微調，PM 不鎖日曆。M2 不動。

**派工前置**（PM 裁決 (e)）：SA 修訂（本次）合入後，Lead 派工前須回報 PM：(1) REQ-035／REQ-158 進度；(2) JS runtime 實測選型結論（QuickJS vs boa_engine；top-level await 支援度）；(3) REQ-110 是否涵蓋 effort 控制——已由 SA 查證：**否**（REQ-110 為 code-review REVIEW.md；effort 載體為 REQ-086，M2 未實作），故 `/effort ultracode` 延後至 REQ-086 落地。未回報前不得派工。
