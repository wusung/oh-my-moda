行號｜任務 ID｜merge hash｜原始碼 file:line（相對 oh-my-moda/crates/）｜分類｜結論
72｜SA-381｜514ddc3ca,89c7a37fe｜oh-my-moda-agent/src/subagent/files/mod.rs:77; oh-my-moda-agent/src/loop_/loop_guard.rs:48; oh-my-moda-agent/src/subagent/mcp_run.rs:93｜不相容｜正確
73｜SA-021｜9612ff01f｜oh-my-moda-agent/src/agent.rs:234; oh-my-moda-config/src/settings/hook_policy.rs:107; oh-my-moda-agent/src/tool/bash.rs:262｜不相容｜正確
77｜SA-349｜bcf2446c5｜oh-my-moda-agent/src/claude_md/imports.rs:69; oh-my-moda-agent/src/context_command.rs:484｜不相容｜正確
78｜SA-182｜bcb92f320,400bee5bb｜oh-my-moda-agent/src/claude_md/rules.rs:66; oh-my-moda-agent/src/loop_/rule_files.rs:16｜不相容｜正確
79｜SA-178｜9ce3ed124｜oh-my-moda-agent/src/auto_memory.rs:23; oh-my-moda-agent/src/tool/memory.rs:58｜不相容｜正確
80｜SA-334｜d380a2b67｜oh-my-moda-agent/src/claude_md.rs:155; oh-my-moda-config/src/output_style.rs:156; oh-my-moda-config/src/auto_memory.rs:31｜不相容｜正確（rc.3 在 safe mode 已移除設定檔的自訂 outputStyle；新增的是連風格檔都不載入）
81｜SA-329｜9ded1882c｜oh-my-moda-agent/src/loop_/mention_files.rs:17｜不相容｜正確
85｜SA-031｜bc142dbd6,36370773f｜oh-my-moda-cli/src/piped_prompt.rs:17; oh-my-moda-cli/src/args/output_format.rs:4｜不相容｜正確
86｜SA-310｜5c65fa670｜oh-my-moda-cli/src/json_schema.rs:14; oh-my-moda-cli/src/commands/default/structured_output.rs:51｜不相容｜正確
87｜SA-034｜aa031bbf7,949cbd268｜oh-my-moda-config/src/run_cost.rs:43; oh-my-moda-config/src/price_table.rs:132; oh-my-moda-cli/src/commands/usage.rs:137｜不相容｜錯誤：預設價與不乘 1.1 只適用 `-p`（total_cost_usd、--max-budget-usd）；/usage、狀態列仍乘 1.1、無單價不計。建議：「`-p` 的花費估算改變：沒有單價的模型以預設價估算（以前是 0）、計入快取 token 與子代理、不再乘 1.1（`/usage` 與狀態列不套用這兩點）。會話紀錄檔……（後句照舊）」
88｜D-324｜de2f0e80e｜oh-my-moda-cli/src/commands/usage/breakdown.rs:88｜不相容｜正確
89｜SA-377｜7235e75cf｜oh-my-moda-cli/src/statusline/payload.rs:171｜不相容｜正確
90｜SA-030｜f5fdb425e｜oh-my-moda-cli/src/args.rs:151｜不相容｜正確（--append-system-prompt-file 為本版新增旗標，「以前會報錯」僅對 --append-system-prompt 有行為意義）
91｜D-041｜bd268d117（後被 a7b33673e 覆蓋）｜oh-my-moda-cli/src/commands/default/print_local.rs:46; oh-my-moda-cli/src/commands/default/print_output_style.rs:35｜不相容｜錯誤：現在是 stdout 印錯誤、結束碼 0（rc.3 接受自訂風格並寫檔）。建議：「`-p "/output-style <自訂風格>"` 改為不接受、不寫設定檔（錯誤印在 stdout，結束碼 0）；-p 要用自訂風格須在設定檔寫 `outputStyle`。」並與第 96 行後半合併
92｜SA-027｜fb8519dcb｜oh-my-moda-cli/src/commands/default/print_unavailable.rs:16｜不相容｜錯誤（範圍過寬）：審查類內建命令仍原文送給模型。建議在「也不送給模型」後加「（`/code-review` 等審查命令除外，原文送給模型）」
93｜SA-040｜19ecbc39d｜oh-my-moda-cli/src/session_helpers.rs:289; oh-my-moda-cli/src/workspace_trust/arg_errors.rs:60｜不相容｜正確
94｜SA-318｜a7b33673e,3c354390f｜oh-my-moda-agent/src/slash_commands/registry.rs:62; oh-my-moda-cli/src/commands/default/print_unavailable.rs:26｜不相容｜正確
95｜SA-318｜cde311370｜oh-my-moda-cli/src/commands/default/print_skill.rs:10｜不相容｜正確
96｜SA-318｜a7b33673e｜oh-my-moda-cli/src/commands/default/print_local.rs:5; oh-my-moda-cli/src/commands/default/print_local.rs:48｜不相容｜正確（與第 91 行矛盾，以本行為準）
97｜D-238｜a419f6e69｜oh-my-moda-config/src/price_table.rs:124; oh-my-moda-config/src/run_cost.rs:49｜不相容｜錯誤（範圍過寬）：`-p` 對價格表外模型用預設價，不是 0。建議：「`/usage` 與狀態列顯示的花費與舊版不同；`moda-opus` 等不在價格表的模型在這兩處改為未計入（花費為 0），`-p` 以預設價估算；要精確計價需設定 `modelPricing`。」
101｜D-276｜0295f7bf7｜oh-my-moda-cli/src/commands/plugin/install/archive.rs:100｜兩者｜正確（網址含 #片段時名稱也會改變；後句已被第 102 行涵蓋）
102｜D-329｜8d291e535｜oh-my-moda-cli/src/commands/plugin/install.rs:92｜不相容｜正確
103｜SA-344｜38ba45243,7719b72c3｜oh-my-moda-cli/src/commands/purge.rs:164; oh-my-moda-cli/src/commands/purge/claude_json.rs:50｜不相容｜正確
104｜SA-335｜50b542d98｜oh-my-moda-cli/src/interactive/replay.rs:19｜不相容｜正確（僅 stdin／stdout 皆為終端時）
105｜SA-395｜ad635b992,858f56df5｜oh-my-moda-cli/src/remote_control/keepalive.rs:9; oh-my-moda-cli/src/remote_control/session.rs:142｜不相容｜正確
106｜D-087｜35c261cef｜oh-my-moda-cli/src/commands/mcp/add_json.rs:81｜都不是｜正確（純新增接受值，建議移出本節）
107｜D-090｜3d226dfae｜oh-my-moda-agent/src/slash_commands.rs:64｜不相容｜正確
108｜D-335｜4e19f3035｜oh-my-moda-agent/src/tool/edit.rs:134｜不相容｜正確
109｜D-099｜64c2b9461｜oh-my-moda-cli/src/commands/auto_mode/mod.rs:28｜不相容｜正確（改為前綴比對）
110｜D-243｜95a88954c,6fe5bbe01｜oh-my-moda-cli/src/statusline/payload.rs:135｜不相容｜正確
111｜D-281｜418ac673e｜oh-my-moda-cli/src/remote_control/slash.rs:12｜兩者｜正確
112｜D-199｜4dcc3598e｜oh-my-moda-cli/src/input_queue.rs:65｜不相容｜正確
113｜D-104｜d7fbd61b0｜oh-my-moda-config/src/auto_mode/defaults.rs:136｜不相容｜正確
114｜D-118｜ca9d7c7bf｜oh-my-moda-cli/src/commands/background/conflict.rs:9｜不相容｜正確
115｜D-168｜8deb30efb｜oh-my-moda-config/src/settings/policy_layers.rs:111｜不相容｜正確（managed 檔為 `{}` 時不受影響；屬放寬限制）
116｜D-309｜e37851c44,0419e5c61｜oh-my-moda-cli/src/commands/auto_mode/reset.rs:123｜不相容｜正確
117｜SA-191｜ccfb3dc4a｜oh-my-moda-agent/src/tool/bash.rs:326; oh-my-moda-agent/src/tool/bash/migrate.rs:34｜不相容｜正確（--bare 與首詞為 sleep 的命令仍照舊終止，可補述）
118｜SA-347｜6fe5bbe01｜oh-my-moda-agent/src/compact/auto.rs:32｜不相容｜正確
119｜SA-347｜77e70c27a｜oh-my-moda-agent/src/history.rs:254｜不相容｜正確
120｜D-337｜afd6708be｜oh-my-moda-cli/src/interactive/background_review.rs:91; oh-my-moda-cli/src/interactive/submission.rs:61｜不相容｜正確
121｜SA-177｜fc193415c｜oh-my-moda-cli/src/setup.rs:488｜不相容｜正確
122｜SA-303｜5bd71f781｜oh-my-moda-cli/src/interactive/bar_input.rs:155; oh-my-moda-cli/src/bottom_bar/edit.rs:190｜不相容｜正確
123｜SA-365｜2287fbde6,b34ebb721｜oh-my-moda-agent/src/model_access/custom.rs:49｜都不是｜正確但相對 rc.3 非變更（rc.3 無自訂供應商），建議移出本節
127｜D-210｜c0dcf7386｜oh-my-moda-cli/src/commands/mcp/add_json.rs:46｜不相容｜正確
128｜SA-315｜e6755033c｜oh-my-moda-agent/src/tool/mcp/result_limit.rs:9｜不相容｜正確（工具宣告 maxResultSizeChars 或設 MAX_MCP_OUTPUT_TOKENS 時上限不同）
129｜SA-316｜361e7d35d｜oh-my-moda-config/src/denied_mcp.rs:217｜兩者｜正確
130｜SA-316｜361e7d35d｜oh-my-moda-config/src/denied_mcp/url_match.rs:32｜兩者｜正確
131｜D-307｜f18841b06｜oh-my-moda-mcp/src/era.rs:44｜不相容｜正確
132｜SA-359｜2d38d712c,ea5bdccc1｜oh-my-moda-cli/src/commands/mcp/health.rs:30; oh-my-moda-model/src/tls/redirect.rs:124; oh-my-moda-mcp/src/timeouts.rs:6｜兩者｜錯誤：10 分鐘總時限 rc.3 已有；rc.3 會話不支援 HTTP MCP，閒置上限只作用於 HTTP（屬新功能）。建議：「`mcp list`／`get` 的健康檢查改為須完成交握才算可達；MCP 的 HTTP 請求（含健康檢查）不再跟隨跨來源重新導向。」
133｜SA-359｜ea5bdccc1｜oh-my-moda-agent/src/tool/mcp/startup.rs:36｜不相容｜正確
134｜D-292｜e12620645｜oh-my-moda-agent/src/tool/agent.rs:506｜不相容｜正確
135｜D-097｜79679c34a｜oh-my-moda-config/src/mcp_events.rs:62｜兩者｜正確
136｜D-098｜45dfb7e8c,ddc11b196｜oh-my-moda-agent/src/tool/mcp/mod.rs:108; oh-my-moda-mcp/src/client.rs:147｜不相容｜正確
137｜SA-051｜78adadee2｜oh-my-moda-cli/src/app.rs:37; oh-my-moda-cli/src/setup/settings_env.rs:34｜不相容｜正確

附註：靜態核對（未執行 cargo／ommd）。54 筆皆已合入 main。下列行的「rc.3 不同」只依 rc.3..main 的合併提交判定，未逐行對照 rc.3 原始碼：78、88、92、95、104、112、122、133。「兩者」＝安全＋不相容。
