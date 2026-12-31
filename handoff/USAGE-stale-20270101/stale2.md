# usage.md 過時敘述核對（main，docs/usage.md 6791 行）
命中行：352（指定關鍵字 261 行，其餘為補充說法）。STALE 2、STILL 297、HISTORY 41、UNKNOWN 6、SKIP 6。

## STALE

### 行 4499
- 原文：`/status` 還沒實作，完成後再顯示。
- 新文字：`/status` 目前不顯示這份清單。
- 證據：oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs:229 呼叫 status_view::command（/status 已實作）；interactive/status_view.rs 內無 beta 欄位（rg -i beta 無命中）。
- 版本：/status 為 v0.12.0 起，尚未出版（v0.11.0-rc.3 無 status_view）。本行位於 `--betas`（v0.12.0 起）段落，不需另標。
- backlog：SA-116 In Progress（第 1 段已合入，驗收 FAIL：Version、Model 欄位）。

### 行 5982
- 原文：互動模式下的斜線命令處理器尚未套用這個旗標。
- 新文字：互動模式的 `/permission-mode` 顯示與切換的就是套用旗標後的模式。
- 證據：cli/src/interactive.rs:86 apply_mode_with_notice(args.permission_mode) → setup.rs:333-345 寫入 settings.permissions.mode → agent/src/agent.rs:294 PlanModeState::new → slash_commands.rs:731 temp_agent.plan_mode 共用 → slash_commands/permission_mode.rs:39-71。
- 版本：v0.11.0-rc.3 已含（interactive.rs:69、slash_commands.rs:706），不需標 v0.12.0。
- backlog：D-057 Done。

## UNKNOWN

- 1721：macOS 清單是否實機核對：程式與 repo 無可證明的實測紀錄（未逐一查 docs/qa、evidence）
- 2150：D-257 為「依程式碼判斷、未實測」；本次唯讀，無法實測，未查 D-257 後續實測紀錄
- 2228：PowerShell 匯入金鑰「尚未實測」：程式碼無法證明，未查 QA 紀錄
- 2240：Windows 登入流程「尚未實測」：同上
- 6238：功能本身為 v0.12.0 標示（STILL）；「macOS 尚未實機驗證」無法由程式判定
- 6629：協定選擇屬版本內行為；「OpenAI 端點尚未實測」無法由程式判定

## HISTORY

行：28、62、465、470、475、597、744、1463、1494、1590、1633、1659、1865、1931、2156、2222、2306、2332、2511、2560、2672、2763、2785、2993、3110、3126、3193、3751、3876、4144、4251、5142、5276、5321、5522、5798、5852、6232、6307、6313、6420
依據：句子描述舊版行為且文中寫明版本界線。界線依文件自述，未逐版以 tag 原始碼回查。

## SKIP

行：247、249、251、255、1961、2234
依據：--restricted 段落（247、249、251、255 及含該旗標的行）、沙箱憑證位置段（1961）、登入憑證路徑段（2234）。pluginRedirects 與參數權限規則在命中行中無另列項目。

## STILL

### A. 版本標示「v0.12.0 起，尚未出版」
行：182、183、184、185、203、240、241、343、497、570、625、638、730、740、806、816、822、826、847、881、898、1015、1210、1217、1403、1441、1508、1512、1513、1514、1531、1547、1562、1618、1718、1727、1885、2002、2133、2303、2451、2452、2660、2718、2801、3089、3090、3113、3161、3167、3172、3236、3275、3281、3286、3305、3384、3445、3468、3645、3687、3688、3690、3691、3692、3694、3696、3712、3755、3779、3808、3898、3911、3943、3993、4051、4215、4325、4326、4341、4352、4447、4463、4483、4535、4612、4639、4805、4825、4858、4944、4950、5037、5049、5061、5175、5193、5209、5270、5280、5306、5314、5315、5337、5339、5340、5341、5458、5482、5711、5712、5722、5796、5838、5843、5910、6365、6367、6383、6486、6625
依據：最新 tag v0.11.0-rc.3。僅抽查 rc.3 是否缺少代表性功能，未逐行回查；本組只判定版本標示，不代表段落內行為逐項驗證。

### B. 限制敘述，原始碼核對仍屬實
- 5：版本說明：git tag 最新 v0.11.0-rc.3
- 49：核准選單只收方向鍵、Enter、數字（ui/src/stdin_gate/menu.rs）
- 168：cloud_session.rs 僅解析與附加本機會話
- 174：遠端固定指令清單 remote_control/slash.rs:12；連線無加密
- 228：host_tools.rs:17 僅六工具；bare:true 禁背景（host_tools.rs:60-61）
- 369：記憶體上限只掛在 Bash launcher（sandbox.rs:224-251）；無 Monitor 工具
- 519、4476：settings env 來源優先序不含專案層（usage 表；setup/settings_env.rs）；D-145 In Progress
- 560：session_helpers.rs:288-312 只接受帶值的 --from-pr
- 616、1039：無 Shift+Tab 模式切換（args/help.rs:104；BackTab 僅用於選單）
- 703、708、712、4109、4126、4129：plugin UNSUPPORTED_FIELDS if/async（plugin/hooks/load.rs:19）；prompt/agent/mcp_tool 不執行（hook_types.rs:14）
- 720：hook/plugin.rs:45 拒絕 ${user_config.}
- 724：無 managed 強制啟用外掛的程式
- 732：commands/plugin/mod.rs:25-30 unsupported::exit
- 735、736：plugin/update.rs：僅 git 來源可更新
- 819：slash_commands/registry.rs 無 /memory、/hooks、/init
- 886、888、4262：max_budget 僅 -p 套用／審查 token 不計（args/max_budget、statusline/print_budget）
- 947：debug 的 api 類別呼叫點僅 api_error.rs:60、model_access.rs:40
- 986、1007：輸入列無游標移動；SA-396 In Progress，未合入
- 1133：commands/mcp/serve.rs:62-76 只處理 initialize
- 1158：/mcp 只有摘要（agent/src/slash_commands/mcp.rs）；SA-304
- 1211、1400：MCP type 清單：websocket 非合法值；sse bail（mcp/src/transport.rs:52）
- 1409：subscriptions/listen 只訂 toolsListChanged（mcp/src/connection.rs:145、http/push/listen.rs:29）
- 1505、1558：effort 已解析不套用（subagent/files/parse.rs:250）
- 1530：subagent/files/parse.rs:25-33 UNSUPPORTED
- 1559：無 REQ-165 鎖定實作（rg strictPluginOnlyCustomization 無命中）
- 1742：no_chrome／chrome_enabled 只在 args.rs
- 1915：無 macOS／Windows 沙箱後端（無 seatbelt/sandbox-exec）
- 1946：沙箱檔案路徑按字面使用，未見萬用字元展開
- 2040、2041：proxy.rs:68 不支援 https://；無 SOCKS（commands/sandbox.rs:20）
- 2146：certificate_masking 只被合併與顯示（commands/sandbox.rs:94）
- 2376：checkpoint.* 只有 layer_merge 讀取
- 2507、2548：頂層 dry_run（args.rs:310）無讀取端；startup-download 敘述未見變更
- 3136：statusline.hideVimModeIndicator 只有設定定義
- 3162、3166、3195：statusline/payload.rs:169 fast_mode 固定 false；無 prompt_id/effort/vim/prompt_cache/pr 欄位；SA-377 In Progress
- 3203：keybindings 僅 report/指令使用，輸入列無載入端；SA-098 Pending
- 3326、3327：用量限制清單，無反證（未逐項重驗定價比對）
- 3671：hooks/src/hook/spawn.rs:43-48 僅外掛 hook 設 CLAUDE_PROJECT_DIR 環境變數
- 3698、3700、3707：hook_events.rs UNSUPPORTED 清單含 SessionEnd 等
- 3804：session_start.rs:13 UNSUPPORTED；無 compact 來源、CLAUDE_ENV_FILE
- 3853：pre_tool_hook.rs:162 Defer 視同 Unset
- 3939：permission_request.rs:280-282 忽略 updatedPermissions
- 4010：rewrite.rs:106 其他工具回 not supported
- 4377：edit.rs:158-200 只剝 BOM，無 UTF-16 解碼
- 4637：匯入只在主載入路徑；ultra.rs:118 直接讀 AGENTS.md
- 4689：claude_md_excludes.rs:30 只收 / 或 ** 開頭
- 4696：vim_mode 模組無使用端；SA-097 Blocked
- 4799：無通用 mcp 工具
- 4887、4910：NODE_TLS 警告 network_notice.rs:21；舊式加密私鑰拒絕 client_identity.rs:29
- 4889：interactive/status_view.rs 無代理／憑證欄位
- 4972、5293：slash_commands.rs:420 訊息「下次啟動生效」；只收 allow|deny
- 5401：git_source.rs 無 ref 欄位
- 5409：plugin/unsupported.rs:16-21 仍不載入；SA-384 In Progress、385/386 Pending
- 6465：args/parse.rs:21 拒絕 stdio
- 6680：provider/key.rs 直接使用 apiKey 原字串，無 ${} 展開（未查設定載入期展開以外路徑）
- 6745：rg allowManagedPermissionRulesOnly 無命中

### C. 設計行為／操作條件說明（非「功能尚未完成」敘述）
行：55、58、188、315、352、450、467、517、520、603、617、655、790、872、1006、1019、1058、1065、1087、1122、1190、1349、1407、1542、1601、1789、1791、1834、1854、1881、1896、1937、1957、1980、2015、2016、2018、2031、2070、2082、2087、2096、2112、2238、2301、2358、2883、2901、2913、2935、3132、3171、3261、3375、3428、3526、3593、3622、3628、3757、3800、3826、3938、4033、4085、4424、4426、4474、4529、4794、4795、4823、4907、4908、4946、5077、5156、5475、5500、5598、5648、5793、5794、5795、5797、5853、5865、5899、5931、6006、6449、6593、6607、6636、6732、6737、6739、6782、6788
依據：句子描述拒絕、忽略、不生效等現行規則或含版本界線的行為，backlog 無對應的「待完成」語意。僅語意判讀，未逐行回查原始碼。
