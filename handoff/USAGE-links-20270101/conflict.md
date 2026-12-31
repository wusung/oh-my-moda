# docs/usage.md 矛盾與重複清單（唯讀稽核，main）
原始碼路徑相對於 `oh-my-moda/crates/`。原文皆已程式比對：在檔中恰好出現一次。
## A. 矛盾／與實作不符
### A1. L126 --permission-prompts auto 的放行範圍
- 對照：L6482
- 原文：
```text
在 `--permission-prompts auto` 模式下，系統會自動允許符合 `--allowed-tools` 且不符合 `--disallowed-tools` 的工具，減少彈出提示頻率。
```
- 建議：
```text
`--permission-prompts auto`（已淘汰）會自動核准原本需要詢問的呼叫，不限於 `--allowed-tools` 清單；deny 規則仍生效，少數一律詢問的操作仍會詢問。請改用 `--permission-mode bypassPermissions`。
```
- 證據：oh-my-moda-agent/src/loop_/prompt_answer.rs:96-103（auto 直接回 Allow）、105-113（always_ask 例外）；oh-my-moda-config/src/permission_prompts.rs:62-68（淘汰）
### A2. L6453 --permission-prompts 接受值
- 對照：L6482
- 原文：
```text
只接受 `host`、`none`；其他值以 exit 1 結束並列出可用值。
```
- 建議：
```text
可用值為 `host`、`none`（已淘汰的 `user`、`deny`、`auto` 仍接受，見本節末）；其他值以 exit 1 結束並列出可用值。
```
- 證據：oh-my-moda-config/src/permission_prompts.rs:47-56
### A3. L448 --settings 與 managed 的優先序
- 對照：L508-515、L5287、L5325
- 原文：
```text
系統會適當合併設定，其中 --settings 有最高優先級。
```
- 建議：
```text
系統會合併設定；`--settings` 高於 user／project／local，低於 managed。
```
- 證據：oh-my-moda-config/src/settings/layer_merge.rs:124-169（managed 逐鍵覆蓋合併結果）
### A4. L3292 modelPricing 讀取哪個 managed 檔
- 對照：L5325
- 原文：
```text
`modelPricing`（只讀 managed settings：`$OMMD_MANAGED_SETTINGS_FILE` 或 `/etc/oh-my-moda/managed-settings.json`）
```
- 建議：
```text
`modelPricing`（只讀 managed settings：`/etc/oh-my-moda/managed-settings.json`；該檔不存在時才讀 `$OMMD_MANAGED_SETTINGS_FILE`）
```
- 證據：oh-my-moda-config/src/model_pricing.rs:124-129；oh-my-moda-config/src/managed_path.rs:53-61
### A5. L934 --debug 類別清單不完整
- 對照：L947、L4633、L4672、L4888
- 原文：
```text
目前的類別有 `startup`、`hooks`、`interrupt`、`mcp`、`settings`。
```
- 建議：
```text
常用類別有 `startup`、`hooks`、`interrupt`、`mcp`、`settings`、`api`、`imports`、`rules`、`network`、`model`、`mentions`、`skills`、`shell`、`memory_limit`、`code-review`。
```
- 證據：oh-my-moda-agent/src/api_error.rs:60、claude_md.rs:226、claude_md/rules.rs:69、loop_/mention_files.rs:69、skill_listing/mod.rs:30、code_review/review_rules.rs:111、tool/bash/memory_limit/linux.rs:55；oh-my-moda-cli/src/setup/network_notice.rs:30、setup/betas.rs:24；oh-my-moda-config/src/shell.rs:49
### A6. L4610 CLAUDE.md 是否讀取（啟動指示檔段落）
- 對照：L303、L4690、L6544
- 原文：
```text
- 不再讀取 CLAUDE.md／CLAUDE.local.md。
```
- 建議：
```text
- 上列五層不讀 CLAUDE.md／CLAUDE.local.md。例外：`--add-dir` 目錄的指示檔（見下文），以及 `@` 引用檔案時附上的子目錄 `CLAUDE.md`。
```
- 證據：oh-my-moda-agent/src/claude_md.rs:55-64、145-147、163-170；oh-my-moda-agent/src/mentions/memory.rs:12
### A7. L1896 managed claudeMd 的排序描述
- 對照：L4596-4610
- 原文：
```text
排在使用者與專案 CLAUDE.md 之前
```
- 建議：
```text
排在使用者與專案 AGENTS.md 之前
```
- 證據：oh-my-moda-agent/src/claude_md.rs:3-9、59-63、143
### A8. L6544 --add-dir 指示檔的載入條件
- 對照：L4690
- 原文：
```text
沒有 `--bare` 時不載入。
```
- 建議：
```text
沒有 `--bare` 時，只有設定 `OMMD_ADDITIONAL_DIRECTORIES_CLAUDE_MD=1`（或 `CLAUDE_CODE_…`）才載入（另含 `*.local.md` 與規則檔）。
```
- 證據：oh-my-moda-agent/src/claude_md.rs:145-147、172-179；oh-my-moda-agent/src/agent/claude_md_load.rs:50-51
### A9. L6556 --agent 的代理來源
- 對照：L1496-1502
- 原文：
```text
代理定義須先透過 `--agents` 登記（CC record 格式 `{<名>: {...}}`）。
```
- 建議：
```text
代理可來自內建類型、`--agents`（CC record 格式 `{<名>: {...}}`）或代理定義檔（`.claude/agents/*.md`，v0.12.0 起）。
```
- 證據：oh-my-moda-cli/src/session_agent.rs:101-108（由 subagent_manager 解析，含代理檔）；oh-my-moda-cli/src/commands/subagent/mod.rs:40（register_agent_files）
### A10. L6769 代理 prompt 是取代還是放在開頭
- 對照：L6568、L6573
- 原文：
```text
代理的 `prompt` 會成為系統提示開頭
```
- 建議：
```text
非內建代理的非空 `prompt` 會取代預設系統提示（內建代理只限制工具）
```
- 證據：oh-my-moda-agent/src/agent.rs:595-598；oh-my-moda-agent/src/subagent/session_agent.rs:47-59
### A11. L6770 設定鍵 agent 的層級順序
- 對照：L6575
- 原文：
```text
設定層順序為 user → project → local，`--settings`／`OMMD_SETTINGS_FILE` 為最高。
```
- 建議：
```text
設定層順序為 user → project → local → `--settings`／`OMMD_SETTINGS_FILE` → managed（最高）。
```
- 證據：oh-my-moda-config/src/settings/layer_merge.rs:137-145（`agent` 由 managed 覆蓋）
### A12. L706 外掛 hook 支援的事件
- 對照：L3741（寫「與上表相同」）
- 原文：
```text
`PreToolUse`、`PostToolUse`、`PostToolUseFailure`、`Stop`、`Interrupt` 的 hook 在主會話、子代理與背景工作中執行。
```
- 建議：
```text
「支援的 hook 事件」所列事件的 hook 在主會話、子代理與背景工作中執行。
```
- 證據：oh-my-moda-agent/src/plugin/hooks/load.rs:178（以 hook_events::is_supported 判定）；oh-my-moda-config/src/settings/hook_events.rs:10-22
### A13. L3526 ommd hooks 列出的事件
- 對照：L3685-3696
- 原文：
```text
`ommd hooks` 列出支援的 hook 事件與其語義：`Interrupt`、`PostToolUse`、`PostToolUseFailure`、`PreToolUse`、`Stop`。
```
- 建議：
```text
`ommd hooks` 列出支援的 hook 事件與其語義（v0.12.0 起共 10 個，見「支援的 hook 事件」）。
```
- 證據：oh-my-moda-cli/src/commands/hooks.rs:13-15；oh-my-moda-config/src/settings/hook_events.rs:10-22
### A14. L4150 HTTP hook 與 SessionStart
- 對照：L3803
- 原文：
```text
適用所有支援的事件
```
- 建議：
```text
適用 `SessionStart` 以外的支援事件（`SessionStart` 只支援 `command`）
```
- 證據：oh-my-moda-hooks/src/hook/session_start.rs:47-52
### A15. L3057 forward-subagent 範例使用已移除的類型
- 對照：L15、L1487
- 原文：
```text
ommd forward-subagent --subagent-type explore --prompt "列出 src 目錄"
```
- 建議：
```text
ommd forward-subagent --subagent-type explorer --prompt "列出 src 目錄"
```
- 證據：oh-my-moda-agent/src/subagent.rs:478-484（未知類型回錯誤）
### A16. L1600 tools 全部不可用時的行為
- 對照：L1551
- 原文：
```text
清單裡沒有任何可用的名稱時，子代理沒有工具可用，不會退回全部工具。
```
- 建議：
```text
清單裡沒有任何可用的名稱時不會退回全部工具；v0.12.0 起 Agent 呼叫回工具錯誤 `would be spawned with zero tools`，不送子代理請求（更早版本：子代理沒有工具可用）。
```
- 證據：oh-my-moda-agent/src/tool/agent.rs:308-336；oh-my-moda-agent/src/subagent/tool_filter.rs:146-157（版本界線依 L1551 與 L1590 推定）
### A17. L1593 --agents 範例使用已淘汰的陣列格式（1）
- 對照：L1582
- 原文：
```text
ommd --agents '[{"name":"doc-reader","description":"只讀文件並摘要","prompt":"你負責閱讀文件並列出重點。","tools":["Read","Grep"]}]' \
```
- 建議：
```text
ommd --agents '{"doc-reader":{"description":"只讀文件並摘要","prompt":"你負責閱讀文件並列出重點。","tools":["Read","Grep"]}}' \
```
- 證據：oh-my-moda-agent/src/subagent/definitions/mod.rs:44-46、217-219
### A18. L2999 --agents 範例使用已淘汰的陣列格式（2）
- 對照：L1582
- 原文：
```text
ommd --agents '[{"name":"sec-auditor","description":"安全審查","prompt":"You audit security."}]' \
```
- 建議：
```text
ommd --agents '{"sec-auditor":{"description":"安全審查","prompt":"You audit security."}}' \
```
- 證據：同上
### A19. L2969 --agents-file 的語法與狀態
- 對照：L458、L1576
- 原文：
```text
`--agents-file <path>` 載入代理檔案，註冊自定義代理類型與其 system prompt，擴充 ommd 的代理能力。
```
- 建議：
```text
`--agents-file` 是不帶值的旗標（已淘汰），表示 `--agents` 的值是檔案路徑：`--agents <path> --agents-file`。建議刪除整節（見 B13）。
```
- 證據：oh-my-moda-cli/src/args.rs:254-256（SetTrue）；oh-my-moda-cli/src/session_agent.rs:60-62（淘汰訊息）
### A20. L4976 Bash 逾時：終止或移入背景
- 對照：L311
- 原文：
```text
Bash 工具的指令逾時後，ommd 會終止該指令產生的所有子程序與孫程序
```
- 建議：
```text
v0.12.0 起前景指令逾時改為移入背景（例外見「Bash 逾時移入背景與 `/tasks`」）。在不移入的情況，以及 v0.11.x 以前逾時時，ommd 會終止該指令產生的所有子程序與孫程序
```
- 證據：版本界線依 L309-324；本項未另查原始碼（列 UNKNOWN U1）
### A21. L4546 非串流呼叫是否仍存在
- 對照：L4536（此句正確）
- 原文：
```text
修正後對齊 Claude Code，所有模型呼叫一律以串流接收：
```
- 建議：
```text
修正後 `-p` 與互動模式的模型呼叫以串流接收；`ommd agent-prompt` 等走 moda `/chat/completions` 的指令仍非串流（見上節）：
```
- 證據：oh-my-moda-model/src/moda.rs:194（`"stream": false`）；oh-my-moda-agent/src/model_access.rs:77-80；oh-my-moda-cli/src/commands/agent_prompt.rs:24
### A22. L990 固定底部區的版本範圍
- 對照：L1003-1009、L1028
- 原文：
```text
適用於 v0.10.0-rc.3 起的 v0.10.0 系列；
```
- 建議：
```text
適用於 v0.10.0-rc.3 起（含之後版本；下圖為 v0.10.x 畫面，v0.11.0 起的文字見下方對照表）；
```
- 證據：oh-my-moda-cli/src/render.rs:112-122（現行版本仍有模式列）
### A23. L136 底部列是否固定顯示 agent 數量
- 對照：L1032-1034
- 原文：
```text
包含權限模式、操作說明以及當前 agent 數量。
```
- 建議：
```text
包含權限模式與操作說明；v0.11.0 起只有存在執行中的 agent 時才顯示數量。
```
- 證據：oh-my-moda-cli/src/render.rs:112-122
### A24. L1010 權限詢問形式（固定底部區）
- 對照：L34-49
- 原文：
```text
- **權限詢問**：出現 y/n 詢問時，打到一半的字會先收起
```
- 建議：
```text
- **權限詢問**：出現核准詢問（選單；逐行模式為 y/n）時，打到一半的字會先收起
```
- 證據：oh-my-moda-agent/src/approval_prompt/dialog.rs:153（選單）；oh-my-moda-agent/src/approval_prompt.rs:31（逐行 y/n）
### A25. L1086 排隊訊息與詢問回答
- 對照：L49
- 原文：
```text
排隊的訊息不會被當成 y/n 的答案
```
- 建議：
```text
排隊的訊息不會被當成核准詢問的回答
```
- 證據：同上
### A26. L2829 貼上折疊是否可展開
- 對照：L1004
- 原文：
```text
避免畫面被過長貼上佔據，可展開查看完整內容。
```
- 建議：
```text
避免畫面被過長貼上佔據；送出時使用完整內容。建議刪除整節（見 B11）。
```
- 證據：oh-my-moda-cli/src/paste.rs:191（只在送出時展開）；互動按鍵僅見 Ctrl+O 看壓縮摘要（interactive/compact_summary.rs:11），未找到展開貼上的操作
### A27. L4705 cleanupPeriodDays 為 0
- 對照：L4762
- 原文：
```text
值無法判定或為 0 時不清理。
```
- 建議：
```text
值無法判定時不清理；`0` 不是合法值（最小 1）。
```
- 證據：oh-my-moda-config/src/retention.rs:25-38
### A28. L1348 外掛 MCP 伺服器是否存在
- 對照：L5409
- 原文：
```text
`.mcp.json`、`--mcp-config` 與外掛提供的伺服器也受限制。
```
- 建議：
```text
`.mcp.json` 與 `--mcp-config` 的伺服器也受限制（外掛附的 MCP 伺服器目前不會載入）。
```
- 證據：oh-my-moda-agent/src/plugin/unsupported.rs:13-24、41-52
## A 附：清單遺漏（非矛盾，選改）
### M1. L4188 HTTP hook 不展開的憑證變數漏列
- 原文：
```text
`OMMD_REMOTE_KEYS` 與它們的舊名（`ANTHROPIC_*`、`OMD_*`）。服務需要驗證時
```
- 建議：
```text
`OMMD_REMOTE_KEYS`、`MCP_CLIENT_SECRET`、`CLAUDE_CODE_CLIENT_KEY_PASSPHRASE` 與它們的舊名（`ANTHROPIC_*`、`OMD_*`）。服務需要驗證時
```
- 證據：oh-my-moda-config/src/env.rs:117-129；oh-my-moda-hooks/src/http/headers.rs:5
### M2. L4086 逾時表漏列 UserPromptSubmit／PermissionRequest
- 原文：
```text
| `Interrupt` | 30 秒 | 只寫入除錯紀錄，turn 仍保持中斷 |
```
- 建議：
```text
| `Interrupt` | 30 秒 | 只寫入除錯紀錄，turn 仍保持中斷 |
| `UserPromptSubmit` | 30 秒 | 預設放行；設 `"onFailure": "block"` 時阻擋 |
| `PermissionRequest` | 600 秒 | 見 `PermissionRequest` 一節 |
```
- 證據：oh-my-moda-hooks/src/hook/timeout.rs:6-16
## B. 重複章節

| # | 主題 | 建議刪除 | 建議保留 | 差異 | 刪除前併入 |
|---|---|---|---|---|---|
| B1 | plugin init | L674-678 | L684-690 | 前者為後者子集 | 無 |
| B2 | subagent_type 內建類型四條 | L1583-1586 | L1485-1488 | 逐字相同（L1583-1586 誤置於 --agents 節） | 無 |
| B3 | --fork-session | L2552-2556 | L587-591 | 內容相同 | SA-081 編號 |
| B4 | --forward-subagent-text | L3067-3073 | L3043-3065（對照 L3043-3052） | 後段只多版本資訊 | 「v0.8.0 候選版不轉發，v0.9.0 起可用（SA-091）」 |
| B5 | forward-subagent 子命令 | L9-16 | L3054-3063 | 前段多 --task-id 與無斜線命令 | `--task-id <ID>`、「沒有 /forward-subagent 斜線指令」、輸出 JSON |
| B6 | update/upgrade | L4730-4738 | L1848-1861 | 後出現者為摘要加指標 | 「下載時顯示進度」、SA-105 編號 |
| B7 | doctor | L2639-2643 | L2437-2456 | 後者只有一句摘要 | SA-085 編號 |
| B8 | mcp add／add-json | L2645-2649 | L1118-1137 | 摘要重複 | SA-086 編號 |
| B9 | 背景工作階段指令 | L2558-2566 | L2568-2617 | 兩節同一指令族 | L2560 v0.8.0 警告的後果說明（L2570 引用它）、L2566 `ommd background …` 別名 |
| B10 | scratchpad | L2959-2965 | L2812-2825 | 後者較完整 | SA-214 編號（D-164 安全提醒兩邊已有） |
| B11 | 貼上折疊 | L2827-2831 | L1004 | 前者簡略且含無依據的「可展開」 | SA-201 編號已在 L1004 |
| B12 | agent-prompt --json | L2191-2200 | L2989-3015 | 同一旗標分兩節 | L2195-2197：--json 時位置參數非必填、與 agent/prompt 互斥、D-085 說明 |
| B13 | --agents-file | L2967-2971 | L1576（對照 L1574-1576） | 後節語法錯誤（見 A19） | 在 L1576 補「不帶值，搭配 `--agents <path>`」 |
| B14 | 環境資訊注入 | L3017-3021 | L6275-6294 | 前者為空泛摘要 | SA-238 編號 |
| B15 | cloud | L4724-4728 | L153-169 | 只有指標 | 無 |
| B16 | --agent 主會話代理 | L6765-6772 | L6554-6583 | 同一功能；後節有 A10、A11 錯誤 | 「v0.12.0 起」版本界線、L6771 MCP 工具過濾、L6772 無模型提示；L6770 的 --safe-mode 句（SKIP 類，原樣搬移） |
| B17 | .worktreeinclude 已知限制 | L4431 | L4433 | 兩段同一缺陷 | 「Write、Edit」字樣 |
| B18 | .mcp.json 核准 | L5148-5169；L1163-1172 | L1174-1196（D-052 節保留 L5140-5147 的 scope 合併） | 規則三處描述；目前互不矛盾 | L5158-5162 模式表、L5160 `[y]/[a]/[N]`、L5168 `[a]` 範圍、L5146 deniedMcpServers；L1169 `mcp list` 行為 |

## SKIP（屬避開類別，不建議改）

- L5372 頂層 `plansDirectory` 範例與 L627 `permissions.plansDirectory`（計畫模式）。
- L6454 plan 模式與 `--permission-prompts auto` 安全提醒。
- auth 子命令重複（L2202 起與 L2633-2637）、device login 重複（L412-414 與 L3035-3041）（登入）。

## UNKNOWN

- U1：A20 的「逾時不移入時仍終止整個行程群組」只依文件 L309-324，未查執行路徑。
- U2：L4207（HTTP hook proxy 只列 HTTP_PROXY／HTTPS_PROXY）與 L4870（模型端點另看 ALL_PROXY）是否為兩套實作，未查證。
- U3：文中 v0.11.x 以前的歷史行為（含 A13、A16 的版本界線）無法由 main 原始碼驗證。

## 逐項核對（rel-pm 親自讀碼，2027-01-01）

路徑相對於 `oh-my-moda/crates/`。版本界線以 `v0.11.0-rc.3`、`v0.10.0` 對照。

| 項 | 核對位置 | 結論 |
|---|---|---|
| A1 | agent/src/loop_/prompt_answer.rs:96-103 | 正確 |
| A2 | config/src/permission_prompts.rs:47-56 | 正確 |
| A3 | config/src/settings/layer_merge.rs:129-145（managed）、347-350（`--settings` 為檔案層最上層） | 正確 |
| A4 | config/src/model_pricing.rs:124-129；managed_path.rs:53-61 | 正確 |
| A5 | agent/src/skill_listing/mod.rs:30；config/src/shell.rs:49；其餘類別見各 `debug::log` 呼叫 | 正確（列為「常用」，另有 `safe-mode`） |
| A6 | agent/src/claude_md.rs:55-66、145-147；mentions/memory.rs:12 | 正確 |
| A7 | agent/src/claude_md.rs:3-9、143 | 正確 |
| A8 | agent/src/claude_md.rs:145-147、172-180 | 正確 |
| A9 | cli/src/session_agent.rs:257、89-120；rc.3 無 `register_agent_files` | 正確 |
| A10 | agent/src/subagent/session_agent.rs:47-59 | 正確 |
| A11 | config/src/settings/layer_merge.rs:137-145、347 | 正確 |
| A12 | agent/src/plugin/hooks/load.rs:175-188；loop_.rs:226 | **修正**：原改寫漏掉子代理與背景工作範圍，已補 |
| A13 | config/src/settings/hook_events.rs `SUPPORTED`（10 筆）；cli/src/commands/hooks.rs:13-15 | 正確；刪掉同句重複引用 |
| A14 | hooks/src/hook/session_start.rs:47-52 | 正確 |
| A15 | agent/src/subagent.rs:433-435、479-481；subagent/builtin.rs:49 | 正確 |
| A16 | agent/src/tool/agent.rs:308-336；rc.3 無該錯誤文字 | 正確 |
| A17 | agent/src/subagent/definitions/mod.rs:44-46、217-218 | 正確 |
| A18 | 同 A17 | 正確 |
| A19 | cli/src/args.rs:254-256 | 正確 |
| A20 | agent/src/tool/bash.rs:324-327；bash/proc_group.rs:138-161；rc.3 無 `mod migrate` | 正確（U1 解除） |
| A21 | model/src/moda.rs:194、226-240；cli/src/commands/agent_prompt.rs:24、83-90；agent/src/agent.rs:433-468 | 正確 |
| A22 | 文件內沒有「對照表」 | **修正**：改指本節末的畫面改變清單 |
| A23 | cli/src/render.rs:112-122；v0.10.0 固定顯示 `N agents` | 正確 |
| A24 | agent/src/approval_prompt.rs:31；approval_prompt/dialog.rs:152-154；rc.3 無選單 | **修正**：補「v0.12.0 起為選單」 |
| A25 | 同 A24 | 正確 |
| A26 | cli/src/paste.rs:189-191 | 正確（原節已刪） |
| A27 | config/src/retention.rs:25-38 | 正確 |
| A28 | agent/src/plugin/unsupported.rs:15-24、42-52 | 正確 |
| M1 | config/src/env.rs:117-130；hooks/src/http/headers.rs:74 | 已補（含自訂供應商金鑰變數） |
| M2 | hooks/src/hook/timeout.rs:6-16；user_prompt.rs:210；permission_request.rs:165、180 | 已補兩列 |
| proxy（U2） | hooks/src/http/proxy.rs:15-54；model/src/tls/proxy_guard.rs:205-245 | 兩套實作，各自的文件敘述與程式相符；差異：HTTP hook 依網址協定選代理、不看 `ALL_PROXY`、本機直連；模型端點不分協定、會看 `ALL_PROXY`、本機也經代理。已在 hook 段註明 |
