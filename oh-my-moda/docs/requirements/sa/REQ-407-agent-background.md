---
id: REQ-407
title: Agent 工具背景執行
status: draft
source: SA-428（含 REQ-403 FR-403-04、AC-403-04）
updated: 2026-12-31
---

# 背景與目的

Claude Code 的子代理預設在背景執行：主對話立刻繼續，子代理結束後以通知送回。ommd 的 `Agent` 工具只能前景執行。backlog 與既有 REQ 沒有涵蓋項（REQ-191 只管 Bash 背景命令；REQ-332 FR-332-19 明記沒有對應 REQ），故新立本份。

# 依據

- 文件：<https://code.claude.com/docs/en/sub-agents#run-subagents-in-foreground-or-background>、<https://code.claude.com/docs/en/env-vars>。
- 實測：CC 2.1.358，bwrap 斷網、假金鑰、loopback stub。`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-428/`：`probe.py`、`probe2.py`、`out/p.txt`、`out/tui.txt`、`out/tui-schema.txt`。

| 情境 | CC 實測 |
|---|---|
| `-p`，`Agent` schema | 有 `run_in_background`（說明：預設背景，只有下一步依賴結果才設 `false`）。省略或 `true` → 背景；`false` → 前景 |
| 互動，`Agent` schema | **沒有** `run_in_background`；省略或模型硬傳 `false` 都在背景跑（fork mode 預設開） |
| `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1`（`-p`） | schema 沒有該參數；傳 `true` 仍前景執行 |
| `-p` 背景子代理未完成、主回合已結束 | 行程等它完成、通知送進模型並回應後才結束；text 輸出含兩個回合的文字 |
| 完成 | 通知 `completed`、摘要 `Agent "<description>" finished`、`<result>`、`<usage>` |
| 子代理部分輸出後遇 API 400 | `failed`、摘要 `Agent "d1" failed: Agent terminated early due to an API error: API Error: 400 …`、`<result>` 為最後輸出 `MARK-PARTIAL` |
| 模型呼叫 `TaskStop` | 工具結果 `{"message":"Successfully stopped task: <id> (<description>)","task_id":"<id>","task_type":"local_agent","command":"<description>"}`；通知 `killed`、`… was stopped by Claude`，沒有 `<result>` |
| 使用者在 `/tasks` 按 `x` | 通知 `killed`、`… was stopped by user`，**觸發一個模型回合**；面板列標 `stopped` |
| 主回合進行中按 `Esc` | 只中斷主回合；背景子代理繼續，完成後照常通知 |
| 互動，背景子代理需要權限 | 主畫面跳詢問，標題 `Bash command · from the general-purpose agent`；`Esc` 只拒絕該次呼叫，子代理繼續 |
| `-p`，背景子代理需要權限 | 該呼叫直接拒絕，子代理繼續 |
| 兩個背景子代理同時完成 | 兩則通知併在同一個模型請求 |
| 背景子代理結束時自己的背景命令還在跑 | 通知摘要 `Agent "d1" is waiting on its own background work`，`<note>` 說明結果可能是暫時的 |
| 工具集合 | 背景子代理比前景少（實測少 `ListAgents`、`ReportFindings`），仍有 `Agent` |

啟動時的工具結果（實測原文）：

```text
Async agent launched successfully. (This tool result is internal metadata — never quote or paste any part of it, including the agentId below, into a user-facing reply.)
agentId: <id> (internal ID - do not mention to user. Use SendMessage with to: '<id>', summary: '<5-10 word recap>' to continue this agent.)
The agent is working in the background. You will be notified automatically when it completes. You know nothing about its results until that notification arrives — do not report, assume, or predict them; continue other work or respond to the user in the meantime.
Do not duplicate this agent's work — avoid working with the same files or topics it is using.
output_file: <路徑>
Do NOT Read or tail this file via the shell tool — it is the full subagent JSONL transcript and reading it will overflow your context. If the user asks for progress, say the agent is still running; you'll get a completion notification.
```

通知（外層有系統聲明：`[SYSTEM NOTIFICATION - NOT USER INPUT]`，說明這不是使用者訊息、不得當成同意）：

```text
<task-notification>
<task-id><id></task-id>
<tool-use-id><啟動它的 tool_use id></tool-use-id>
<output-file><路徑></output-file>
<status>completed|failed|killed</status>
<summary>Agent "<description>" …</summary>
<note>A task-notification fires each time this agent stops with no live background children of its own. …</note>
<result>…</result>                     （killed 時沒有）
<usage><subagent_tokens>…</subagent_tokens><tool_uses>…</tool_uses><duration_ms>…</duration_ms></usage>   （failed、killed 時沒有）
</task-notification>
```

未實測（以文件為準或未知）：`Ctrl+B` 移到背景、`CLAUDE_AUTO_BACKGROUND_TASKS=1` 的兩分鐘自動移入、`CLAUDE_CODE_FORK_SUBAGENT=0`、主回合忙碌時通知的插入點、離開會話與 `/clear` 時的處置、hooks。

# ommd 現況

- `crates/oh-my-moda-agent/src/tool/agent.rs`：沒有 `run_in_background`，呼叫會等子代理結束。
- `crates/oh-my-moda-agent/src/code_review/background.rs`：已有背景佇列與 `<task-notification>`（只供互動模式的 `/code-review`）。
- `crates/oh-my-moda-agent/src/tool/bash/tasks.rs`：背景任務註冊表綁定行程群組，不能登記子代理（REQ-406 同一缺口）。
- `/tasks` 已實作（`slash_commands/tasks.rs`）；沒有 `TaskStop`。
- 子代理 transcript：`crates/oh-my-moda-agent/src/subagent/transcript.rs`。

# 功能需求

- FR-407-01（啟動方式）：互動模式中主對話啟動的子代理一律背景執行，schema 不含 `run_in_background`。`-p` 的 schema 含該參數，省略或 `true` 為背景，`false` 為前景。**例外（PM 2027-01-01）：** 互動模式沒有固定底部區（例如 `TERM=dumb`）時，子代理維持前景，否則權限詢問永遠等不到回答。
- FR-407-02（停用與定義）：`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` 時一律前景、不提供參數。代理定義 `background: true` 時即使傳 `false` 也在背景（REQ-332 C14；本項取代 FR-332-19 的忽略與警告）。
- FR-407-03（啟動結果）：`tool_use` 立即得到啟動結果（id、不得預測結果、不得重做其工作）。只提 ommd 實際有的工具與檔案：沒有 `SendMessage` 時不寫續接句；沒有可讀的 transcript 時不寫 `output_file`。
- FR-407-04（通知）：子代理結束時送一則通知給主對話，格式與狀態如上；外層帶「非使用者輸入、不構成同意」聲明。主對話閒置時觸發模型回應；忙碌時排隊，不插斷進行中的工具；同時待送的多則併入同一請求。子代理輸出先經 REQ-404（SA-418）掃描與既有遮蔽。
- FR-407-05（API 錯誤）：背景子代理遇 API 錯誤 → `failed`，摘要含錯誤，`<result>` 為最後輸出（REQ-403 FR-403-04）。
- FR-407-06（停止）：`TaskStop`（`task_id`）與 `/tasks` 都能停止；停止連同它的子代理與其前景呼叫。通知為 `killed`，區分 `by Claude`／`by user`；使用者停止時也觸發模型回合（照 CC；MCP 背景項不觸發，見 REQ-406 FR-406-05）。
- FR-407-07（中斷）：`Esc` 中斷主回合不停止背景子代理。
- FR-407-08（權限）：背景子代理的詢問在主畫面出現並標明代理類型；拒絕只影響該次呼叫；「本會話允許」套用到整個會話〔文〕。`-p` 與前景相同的拒絕／`--permission-prompt-tool` 規則。
- FR-407-09（`-p` 結束）：等所有背景子代理結束、通知處理完才結束行程。結果筆數、`num_turns`、`--max-turns`（每個回合各自計算，用盡不取消背景項、不停止等待）與結束碼照 REQ-406 FR-406-11。`--max-budget-usd` 在通知回合的行為未實測。
- FR-407-10（離開）：離開會話時停止所有背景子代理。
- FR-407-11（共用註冊）：任務註冊、`/tasks`、通知佇列、`TaskStop` 與 REQ-406（MCP 背景呼叫）、Bash 背景命令（REQ-191）為同一套；每項有 `task_id`、類型（`local_agent`／MCP／bash）、描述、狀態、起始時間、停止方法。`/code-review` 的背景佇列併入。
- FR-407-12（上限與巢狀）：併發上限與深度沿用 REQ-405（SA-419），前景背景一起算。子代理啟動的子代理是否背景依同一規則；子代理只在自己的背景子代理與背景命令結束前回報時，摘要標明在等自己的背景工作。
  - **PM 裁決（2027-01-01，SA-420 合併設計）：** 第一版子代理仍在等自己的項目時不送暫時通知，只送最後一則（取代上句的摘要標示）；CC 會多送一則，列為缺口 SA-435。子代理只能停止自己啟動的項目（較嚴；CC 未實測）。
- FR-407-13（詢問時機與通知 hook）：背景子代理的權限詢問在發生時立即顯示，即使主回合的工具仍在執行；回答不影響主工具。通知回合執行 `UserPromptSubmit`（REQ-406 FR-406-12）。
- FR-407-14（詢問中的按鍵；CC 2.1.358 實測）：背景子代理的詢問顯示時，`Esc`、選 `No` 只拒絕該次呼叫（子代理收到 `The user declined it` 並繼續；主回合正在執行的工具不中斷）；**單按一次 `Ctrl+C` 無任何效果**（詢問仍在、不拒絕、不中斷主回合、不退出）；連按兩次（間隔 0.3 秒）等同拒絕，程式不退出。
- FR-407-15（多個詢問的順序）：依提出先後顯示，不分主對話或背景子代理；後到者排隊、不搶走顯示中的詢問，有兩個以上時標 `1 of 2`。
- FR-407-16（詢問中切換模式）：選項 `Yes, and switch to auto mode` 核准該次呼叫並把**整個會話（含主對話）**切為 auto；選一般 `Yes` 不改模式。詢問中 `Shift+Tab` 不切模式（第 1 項改為 `Yes, and tell Claude what to do next`）。主對話的 Bash 詢問相同（SA-441 實測，CC 2.1.358）：游標在第 1 項時 `Shift+Tab` 與 `Tab` 等效，輸入文字後按 `Enter` → 命令執行，文字在 tool_result 之後以使用者訊息送出；游標在第 2、3 項時 `Shift+Tab` 無作用；游標在 `No` 時與 `Tab` 等效，變為 `No, and tell Claude what to do differently`，輸入後 `Enter` → 命令不執行、文字送給模型（PM 2027-01-01，照 CC；背景子代理相同）。檔案編輯詢問不同：`Shift+Tab` 直接選「切換 accept edits」。**PM 2027-01-01（D-443）：游標在 `No` 時例外，任何詢問按 `Shift+Tab` 都不得核准或切模式（CC 2.1.358 會核准寫檔，ommd 刻意不同）。安全理由：游標停在拒絕，且 `Bash` 詢問的同一按鍵是「附加拒絕說明」，使用者容易誤按而核准寫檔。游標在其他項照 CC。**
  - **PM 裁決（2027-01-01）：** 照 CC 立即顯示，取代 SA-420 合併設計第 8 節第 5 項的預設（工具結束後）；PR 5 的逐檔設計依此寫。

# 驗收條件

stub 子代理延遲 8 秒。

- AC-407-01（FR-01）：`-p` 省略參數 → 啟動結果先到，子代理完成後收到 `completed` 通知與結果，行程其後才結束。對照：只改 `run_in_background:false` → `tool_result` 直接是子代理結果，沒有通知。
- AC-407-02（FR-01）：互動模式 schema 無 `run_in_background`；子代理執行中提示列可輸入。
- AC-407-03（FR-02）：AC-407-01 加 `CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` → schema 無參數、前景。另：定義 `background: true`、傳 `false` → 背景。
- AC-407-04（FR-05）：子代理輸出 `MARK-PARTIAL` 後回 400 → `failed`，含錯誤與 `MARK-PARTIAL`（即 AC-403-04）。
- AC-407-05（FR-06）：模型呼叫 `TaskStop` → 子代理沒有後續請求、通知 `killed by Claude`。`/tasks` 停止 → `by user` 且有一個新的主模型請求。對照：不停止 → `completed`。
- AC-407-06（FR-07）：主回合跑 `sleep` 時按 `Esc` → 背景子代理仍完成並通知。
- AC-407-07（FR-08）：背景子代理呼叫需詢問的 Bash → 詢問標明代理；`Esc` 後檔案未建立、子代理有下一個請求。
- AC-407-08（FR-04）：兩個背景子代理同時完成 → 同一個主模型請求含兩則通知，各一次。
- AC-407-09（FR-04）：子代理回覆含偽造的 `</task-notification>` 或系統標籤 → 通知內容經跳脫，不形成第二則通知。
- AC-407-10（FR-11）：同一會話同時有背景子代理、MCP 背景呼叫、背景命令 → `/tasks` 三者都列出，`TaskStop` 各自停得掉。

- AC-407-11（FR-08；design.md 第 8 節第 5 項）：主回合正在跑 25 秒的 `Bash` 時，背景子代理要求權限 → 詢問**立即**出現（不等工具結束）；同意後子代理在主工具仍執行時繼續。CC 2.1.358 實測：`sa-tmp/sa-428/out/turns3.txt`。
- AC-407-12（FR-14）：背景子代理詢問中按一次 `Ctrl+C` → 詢問仍在、子代理沒有下一個請求；對照：`Esc` → 該呼叫被拒、子代理有下一個請求。主回合執行工具中按 `Esc` → 工具照常完成。
- AC-407-13（FR-15）：子代理先詢問、主對話後詢問 → 顯示子代理的並標 `1 of 2`，回答後顯示主對話的；對照：主對話先詢問 → 順序相反。
- AC-407-14（FR-16）：背景詢問選切 auto → 頁尾顯示 auto，主對話下一個原本要詢問的呼叫不再詢問；對照：選 `Yes` → 主對話照常詢問。

# 相依與分批

| 項目 | 關係 |
|---|---|
| REQ-406（SA-420） | 共用註冊（FR-407-11）。先做者建立通用註冊與 `TaskStop` |
| REQ-403 | FR-403-04 由 FR-407-05 實現；前景部分（FR-403-01～03）先行不受阻 |
| REQ-404（SA-418） | 通知內的子代理輸出要過掃描 |
| REQ-405（SA-419） | 上限計數 |
| SA-328 | 無前置：背景啟動立即返回，不需並行執行工具 |
| SA-149 | 續接（`SendMessage`）不在本份 |
| REQ-158 FR-158-28 | teammate 不得起背景子代理 |

建議批次：(1) 通用註冊＋背景啟動＋通知＋`-p` 等待（FR-01～05、09～11）；(2) 停止與 `/tasks`（FR-06、07）；(3) 互動權限詢問（FR-08）。第 3 批前，背景子代理需詢問的呼叫一律拒絕。

**PM 裁決（2026-12-31）：** OQ-1～4 照預設。分批加一項限制：第 2、3 批完成前，互動模式維持前景，不改預設（否則子代理停不掉，需詢問的呼叫由可詢問變成直接拒絕）；第 1 批只對 `-p` 生效。

# 待決事項

| OQ | 問題 | 預設做法 |
|---|---|---|
| OQ-1 | 互動模式照 CC 一律背景（模型不能要求等待） | 照 CC；`CLAUDE_CODE_FORK_SUBAGENT=0` 恢復參數〔文〕列後續 |
| OQ-2 | 是否做 `Ctrl+B` 與 `CLAUDE_AUTO_BACKGROUND_TASKS` | 本份不做，另立 Low |
| OQ-3 | `/clear`、`/resume` 換對話時執行中的子代理 | 繼續跑，完成只顯示、不送模型（比照 `code_review` D-124） |
| OQ-4 | 背景子代理是否縮減工具集 | 只移除 ommd 中需要主畫面互動的工具；不逐一比照 CC 清單 |

# 變更紀錄

- 2026-12-31：初版（sa，CC 2.1.358 實測）。
- 2027-01-01：FR-407-09 依實測更正（`--max-turns` 不會結束等待）（sa）。
- 2027-01-01：實測詢問時機與通知 hook，新增 FR-407-13、AC-407-11（sa）。
- 2027-01-01：實測詢問中 `Ctrl+C`／`Esc`、多詢問順序、切 auto（`docs/architecture/SA-420/probes-pr5b/`），新增 FR-407-14～16、AC-407-12～14（sa）。未測：主回合執行工具中連按兩次 `Ctrl+C`。
- 2027-01-01：SA-441 主對話詢問的 `Shift+Tab`（`docs/architecture/SA-441/`）（sa）。

## CC 2.1.358 實測：子代理呼叫經 `--permission-prompt-tool`（sa 2027-01-01，D-440，`docs/architecture/D-440/`）

`-p --permission-mode default`，核准工具為 stdio MCP。

| 項目 | 結果（前景子代理與主會話相同；背景子代理只測 `allow`） |
|---|---|
| 核准工具收到的參數 | `tool_name`、`input`、`tool_use_id`；`_meta` 只有 `claudecode/toolUseId`、`progressToken`。**沒有子代理識別欄位** |
| 回 `allow` | 子代理的命令執行 |
| 核准工具逾時（`MCP_TOOL_TIMEOUT=4000`） | 命令不執行；該呼叫回錯誤 `Error calling tool (Bash): MCP server "perm" tool "approve" timed out after 4s` |
| 伺服器中斷（行程結束） | 命令不執行；回錯誤 `Error calling tool (Bash): Connection closed` |
| 會話 | 兩種失敗都不中止，`rc=0` |

核准工具不出現在主會話與子代理的工具清單。未測：巢狀子代理、未設 `MCP_TOOL_TIMEOUT` 時的逾時長度、背景子代理的逾時與中斷。

**PM 裁決（2027-01-01，D-440）：照 CC。** 核准工具只收 `tool_name`、`input`、`tool_use_id`，不加子代理識別欄位；逾時或伺服器中斷時命令不執行、該呼叫回錯誤、會話不中止。

## CC 2.1.358 實測：`Bash` 詢問的 `Shift+Tab`（sa 2027-01-01，`docs/architecture/SA-441/`）

四個選項：`Yes`／`always allow access…` 或 `don’t ask again…`／`switch to auto mode`／`No`。

| 游標位置 | 主會話與背景子代理 |
|---|---|
| `Yes` | 變成 `Yes, and tell Claude what to do next`（與 `Tab` 同）；打字後 Enter → 命令執行、文字送出 |
| 第 2、3 項 | 無作用 |
| `No` | 變成 `No, and tell Claude what to do differently`；打字後 Enter → 命令不執行（`Not run · rejected`） |

「Bash 詢問同時有 accept edits 項」未能重現：`mkdir`、`echo x > f`、`python3 -c` 的詢問框都沒有該選項。

**與現行敘述的差異（請 pm 裁決）：** 「非第 1 項無作用」不含 `No`；`No` 上的 `Shift+Tab` 有作用。

## CC 2.1.358 實測：核准工具在請求中的可見性（sa 2027-01-01，D-440，`docs/architecture/D-351/`）

| 條件 | 主會話與子代理請求的 `tools` |
|---|---|
| 帶 `--permission-prompt-tool` | 沒有該核准工具 |
| 不帶旗標、`ENABLE_TOOL_SEARCH=false`（對照） | 有 |

不帶旗標且工具搜尋開啟（預設）時，MCP 工具延後載入，清單中本來就沒有，不能作對照。

## CC 2.1.358 實測：各類詢問的 `Shift+Tab`（sa 2027-01-01，D-443，`docs/architecture/D-443/`）

互動 PTY、`default` 模式。游標移到指定項目後按 `Shift+Tab`。

| 詢問 | 游標在 `Yes` | 游標在中間項 | 游標在 `No` |
|---|---|---|---|
| `Write`、`Edit` | 核准、寫檔、切 accept edits | 同左 | **同左（會寫檔）** |
| cwd 外 `Read` | 核准並讀取 | 同左 | **同左（會讀取）** |
| `Bash` | 開啟附加說明（核准） | 無作用 | 開啟附加說明（拒絕） |
| MCP 工具 | 開啟附加說明（核准） | 無作用 | 開啟附加說明（拒絕） |
| `WebFetch` | 無作用 | 無作用 | 無作用 |

- `Bash`、MCP 的 `No` 開啟附加說明後：空白 `Enter` → 拒絕，不送出後續請求；輸入文字 → 拒絕，文字隨拒絕送給模型。
- 「無作用」的列其後按 `Enter` 執行游標所在項目。
- FR-407-16「檔案編輯詢問 `Shift+Tab` 直接選切換 accept edits」不分游標位置，與本表一致。ommd 在 `No` 上的例外見 FR-407-16（PM 2027-01-01：不核准、不切模式，含 `Read`）。

