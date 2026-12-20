## v0.8.0-rc.10（2026-12-20，BATCH-20261209-2218，部署 a099376c0）
- D-036: MCP 工具實際連線 stdio MCP 伺服器呼叫工具與讀取資源；ommd 結束（含 Ctrl+C、SIGTERM）時一併關閉伺服器子程序
- D-038: tool_result 的 is_error 依工具的結構化結果判定，成功輸出內含 "Error" 字樣不再被誤標為錯誤
- D-048: 模型串流中途的 API 錯誤與空回應會明確顯示錯誤並以非 0 結束，不再以空白回應靜默結束
- D-051: Bash 工具逾時會終止整個行程群組，不再留下孫程序
- D-055: `ommd memory write` 會把新記憶寫入 MEMORY.md 索引（內容沒有 frontmatter 時也會），`memory list` 不再輸出空白
- D-056: 互動模式沒帶 `--model` 時改讀 settings 的 model.name 與 OMMD_MODEL，不再寫死 moda 導致端點回 400
- D-049: `-p` 文字模式與 auto 模式審查改用串流接收，模型生成超過 120 秒也不再被讀取逾時切斷
- D-059: 未設 plansDirectory 時，ExitPlanMode 計畫檔寫到家目錄的 ~/.moda/plans，不再在專案目錄建立字面 `~` 資料夾
- D-062: Grep 工具遇到非 UTF-8 檔案不再整次搜尋失敗，比對行為對齊 ripgrep（OMMD-UTF8-ERROR）
- SA-211: --project 隔離 auto-memory 專案目錄，`ommd --project <名稱> memory list` 列出該專案記憶
- D-034: 在 linked worktree 中以 bypass 或 auto 權限模式執行時，可寫入 worktree 以外的路徑（deny 規則仍生效，另一個 linked worktree 仍隔離）
- D-035: 工具被權限設定或 hook 拒絕時，tool_result 標為 is_error=true，stream-json／SDK 能分辨被拒
- D-040: Windows 建置修正，unix 專屬檔案權限碼只在 unix 編譯（無使用者可見變化：Linux 執行檔行為不變）
- SA-176: cleanupPeriodDays 會話保留期：啟動時在背景清除超過保留天數的會話檔
- SA-196: --max-turns 回合上限：-p 預設不限回合，達上限先收尾再以 error_max_turns 結束；說明列在 --help
- D-025: Edit 工具 new_string 引數驗證，修復「Missing or invalid 'new_string'」失誤
- D-026: session/task 對應修復，避免 session 檔案 task 與實際工作目錄不匹配
- D-027: session/task 驗證輔助函式拆出，修復對應邏輯並減少 async_main 行數
- D-028: worktree 隔離 cwd 偵測修復，避免誤封測試存取
- D-032: 在一般 git repo（不是 linked worktree）內不再誤套 worktree 隔離，可以正常讀取 repo 外的檔案
- D-033: 模型請求不再在 30 秒時被切斷，長回應（例如 auto-mode critique）可以完整完成
- D-037: 子代理（Agent 工具）會執行模型要求的工具並回傳結果，不再只發一次請求就以空輸出結束
- SA-008: Memory：讀取 user／project／local 各層 AGENTS.md 並依序注入；某一層讀不到時印出警告、其他層照常載入
- SA-094: Checkpointing/rewind 子命令
- SA-095: Output style 輸出風格切換；`ommd -p "/output-style <風格>"` 在本機切換並寫入 .claude/settings.local.json，不送模型
- SA-097: Vim mode 編輯引擎
- SA-098: Keybindings 子命令與設定
- SA-099: /context 視窗使用量視覺化；終端寬度不足時自動改用列表顯示
- SA-101: Insights 使用模式報告；每次產生帶時間戳的報告副本，逾保留期（cleanupPeriodDays，預設 30 天）的舊報告自動清理
- SA-103: Cloud 功能 --cloud：可用 https://claude.ai/code/<id> 網址附加既有會話；會話不存在、非 claude.ai 網址、空 ID 或格式錯誤時明確報錯並以非 0 結束碼結束
- SA-105: update/upgrade 子命令：檢查與安裝新版，下載顯示進度（REQ-105）
- SA-107: --autocompact 啟動旗標，設定本次 session 的自動壓縮視窗（REQ-107）
- SA-113: /autocompact 指令與 settings autoCompactWindow 設定自動壓縮視窗（REQ-094）
- SA-272: MCP 工具參數級 deny/ask 規則
- SA-273: pluginRedirects 受管理設定：組織可把使用者從某個外掛導向市集中經審核的副本；只讀受管理設定層，原外掛改為停用而不刪除
- D-004: 修復 instance 測試操作真實 herdr 與 root_pane 路徑／ETXTBSY 並行寫入競態（無使用者可見變化）
- D-022: session 接續修復：-c 可選到具名 session，--name 具名 session 不再共用佔位 UUID
- SA-011: 設定檔層級（--settings／--setting-sources 載入與合併多層設定）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-065: doctor 子命令，診斷安裝狀態、設定檔、API 連線；輸出格式對齊 Claude Code，Commit 顯示建置版本、不受目前目錄影響
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-090: setup-token 子命令：從 stdin 或不回顯的終端讀取 moda 簽發的長效憑證，經端點驗證後才寫入；憑證失效時 -p 提示重新執行 setup-token
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-212: --remote-control-client <ADDR> 連線到遠端控制伺服器
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: --include-partial-messages，stream-json 輸出包含原始串流事件
- SA-220: ommd session 子命令
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換
- SA-250: 子代理 system prompt，明確標示子代理身份

### 未通過驗收，待重做
- D-020: 互動模式非法 UTF-8 輸入直接終止 session
- SA-039: forward subagent text（REQ-039）
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-058: --no-chrome 選項
- SA-060: ultrareview 子命令（本機 moda 多代理程式碼審查，尚未實作）
- SA-066: mcp 子命令群組（啟動時不讀 .mcp.json，待 D-052／D-053 修正）
- SA-070: Allowed tools（未完成）
- SA-073: --max-tokens 旗標
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載
- SA-079: --config <path> 載入單一 JSON/YAML 設定檔（REQ-022；與 SA-011 設定層級不同）
- SA-082: 背景會話 REQ-062 其餘行為（--bg 啟動、名稱前綴 attach、stop 後可 --resume、respawn --all）
- SA-083: plugin 子命令群組
- SA-084: auth 子命令族
- SA-086: mcp add/add-json 子命令
- SA-087: auto-mode 子命令群組
- SA-088: import 子命令
- SA-089: purge 子命令
- SA-091: --forward-subagent-text 旗標（stream-json；REQ-071）
- SA-092: update/upgrade 下載完整性驗證、原子替換與失敗不毀損安裝（REQ-072），基本 update/upgrade 見 SA-105
- SA-093: Sandbox 子命令與讀取限制規則
- SA-096: Status line 與 /statusline（狀態列未提供 context 使用量欄位）
- SA-100: /usage /cost /stats 用量與花費（受管理計價係數未套用）
- SA-102: install 指令安裝 Claude Code 原生建置
- SA-104: 背景會話管理子命令 agents/attach/logs/stop/rm/respawn（logs 未輸出內容、attach 未接上會話）
- SA-110: /goal 完成條件迴圈（目標未寫入會話，續接後遺失）
- SA-111: Session recap /recap（自動摘要未接上觸發時機）
- SA-117: accept-program 子命令（核准結果未被其他路徑讀取）
- SA-118: Interrupt hook event（中斷時未觸發 hook）
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-201: 大段貼上折疊（paste collapsing）
- SA-202: agent loop 對齊
- SA-203: plan mode 完整語意
- SA-210: 互動佈局對齊 Claude Code
- SA-217: agent-prompt 子命令
- SA-221: auth login/logout/status 登入（模型請求未採用登入憑證，無 /login、/logout）
- SA-255: 啟動畫面歡迎框對齊 Claude Code
- SA-258: 裝置管理登入（managed setting；待 SA-221 完成）
- SA-271: /code-review --stack 堆疊分支審查（待 /code-review 基礎命令 SA-294 完成）

## v0.8.0-rc.9（2026-12-20，BATCH-20261209-2218，部署 9849181ee）
- D-036: MCP 工具實際連線 stdio MCP 伺服器呼叫工具與讀取資源；ommd 結束（含 Ctrl+C、SIGTERM）時一併關閉伺服器子程序
- D-038: tool_result 的 is_error 依工具的結構化結果判定，成功輸出內含 "Error" 字樣不再被誤標為錯誤
- D-048: 模型串流中途的 API 錯誤與空回應會明確顯示錯誤並以非 0 結束，不再以空白回應靜默結束
- D-051: Bash 工具逾時會終止整個行程群組，不再留下孫程序
- D-055: `ommd memory write` 會把新記憶寫入 MEMORY.md 索引（內容沒有 frontmatter 時也會），`memory list` 不再輸出空白
- D-056: 互動模式沒帶 `--model` 時改讀 settings 的 model.name 與 OMMD_MODEL，不再寫死 moda 導致端點回 400
- D-034: 在 linked worktree 中以 bypass 或 auto 權限模式執行時，可寫入 worktree 以外的路徑（deny 規則仍生效，另一個 linked worktree 仍隔離）
- D-035: 工具被權限設定或 hook 拒絕時，tool_result 標為 is_error=true，stream-json／SDK 能分辨被拒
- D-040: Windows 建置修正，unix 專屬檔案權限碼只在 unix 編譯（無使用者可見變化：Linux 執行檔行為不變）
- SA-176: cleanupPeriodDays 會話保留期：啟動時在背景清除超過保留天數的會話檔
- SA-196: --max-turns 回合上限：-p 預設不限回合，達上限先收尾再以 error_max_turns 結束；說明列在 --help
- D-025: Edit 工具 new_string 引數驗證，修復「Missing or invalid 'new_string'」失誤
- D-026: session/task 對應修復，避免 session 檔案 task 與實際工作目錄不匹配
- D-027: session/task 驗證輔助函式拆出，修復對應邏輯並減少 async_main 行數
- D-028: worktree 隔離 cwd 偵測修復，避免誤封測試存取
- D-032: 在一般 git repo（不是 linked worktree）內不再誤套 worktree 隔離，可以正常讀取 repo 外的檔案
- D-033: 模型請求不再在 30 秒時被切斷，長回應（例如 auto-mode critique）可以完整完成
- D-037: 子代理（Agent 工具）會執行模型要求的工具並回傳結果，不再只發一次請求就以空輸出結束
- SA-008: Memory：讀取 user／project／local 各層 AGENTS.md 並依序注入；某一層讀不到時印出警告、其他層照常載入
- SA-094: Checkpointing/rewind 子命令
- SA-095: Output style 輸出風格切換；`ommd -p "/output-style <風格>"` 在本機切換並寫入 .claude/settings.local.json，不送模型
- SA-097: Vim mode 編輯引擎
- SA-098: Keybindings 子命令與設定
- SA-099: /context 視窗使用量視覺化；終端寬度不足時自動改用列表顯示
- SA-101: Insights 使用模式報告；每次產生帶時間戳的報告副本，逾保留期（cleanupPeriodDays，預設 30 天）的舊報告自動清理
- SA-103: Cloud 功能 --cloud：可用 https://claude.ai/code/<id> 網址附加既有會話；會話不存在、非 claude.ai 網址、空 ID 或格式錯誤時明確報錯並以非 0 結束碼結束
- SA-105: update/upgrade 子命令：檢查與安裝新版，下載顯示進度（REQ-105）
- SA-107: --autocompact 啟動旗標，設定本次 session 的自動壓縮視窗（REQ-107）
- SA-113: /autocompact 指令與 settings autoCompactWindow 設定自動壓縮視窗（REQ-094）
- SA-272: MCP 工具參數級 deny/ask 規則
- SA-273: pluginRedirects 受管理設定：組織可把使用者從某個外掛導向市集中經審核的副本；只讀受管理設定層，原外掛改為停用而不刪除
- D-004: 修復 instance 測試操作真實 herdr 與 root_pane 路徑／ETXTBSY 並行寫入競態（無使用者可見變化）
- D-022: session 接續修復：-c 可選到具名 session，--name 具名 session 不再共用佔位 UUID
- SA-011: 設定檔層級（--settings／--setting-sources 載入與合併多層設定）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-065: doctor 子命令，診斷安裝狀態、設定檔、API 連線；輸出格式對齊 Claude Code，Commit 顯示建置版本、不受目前目錄影響
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-090: setup-token 子命令：從 stdin 或不回顯的終端讀取 moda 簽發的長效憑證，經端點驗證後才寫入；憑證失效時 -p 提示重新執行 setup-token
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-212: --remote-control-client <ADDR> 連線到遠端控制伺服器
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: --include-partial-messages，stream-json 輸出包含原始串流事件
- SA-220: ommd session 子命令
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換
- SA-250: 子代理 system prompt，明確標示子代理身份

### 未通過驗收，待重做
- D-020: 互動模式非法 UTF-8 輸入直接終止 session
- SA-039: forward subagent text（REQ-039）
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-058: --no-chrome 選項
- SA-060: ultrareview 子命令（本機 moda 多代理程式碼審查，尚未實作）
- SA-066: mcp 子命令群組（啟動時不讀 .mcp.json，待 D-052／D-053 修正）
- SA-070: Allowed tools（未完成）
- SA-073: --max-tokens 旗標
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載
- SA-079: --config <path> 載入單一 JSON/YAML 設定檔（REQ-022；與 SA-011 設定層級不同）
- SA-082: 背景會話 REQ-062 其餘行為（--bg 啟動、名稱前綴 attach、stop 後可 --resume、respawn --all）
- SA-083: plugin 子命令群組
- SA-084: auth 子命令族
- SA-086: mcp add/add-json 子命令
- SA-087: auto-mode 子命令群組
- SA-088: import 子命令
- SA-089: purge 子命令
- SA-091: --forward-subagent-text 旗標（stream-json；REQ-071）
- SA-092: update/upgrade 下載完整性驗證、原子替換與失敗不毀損安裝（REQ-072），基本 update/upgrade 見 SA-105
- SA-093: Sandbox 子命令與讀取限制規則
- SA-096: Status line 與 /statusline（狀態列未提供 context 使用量欄位）
- SA-100: /usage /cost /stats 用量與花費（受管理計價係數未套用）
- SA-102: install 指令安裝 Claude Code 原生建置
- SA-104: 背景會話管理子命令 agents/attach/logs/stop/rm/respawn（logs 未輸出內容、attach 未接上會話）
- SA-110: /goal 完成條件迴圈（目標未寫入會話，續接後遺失）
- SA-111: Session recap /recap（自動摘要未接上觸發時機）
- SA-117: accept-program 子命令（核准結果未被其他路徑讀取）
- SA-118: Interrupt hook event（中斷時未觸發 hook）
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-201: 大段貼上折疊（paste collapsing）
- SA-202: agent loop 對齊
- SA-203: plan mode 完整語意
- SA-210: 互動佈局對齊 Claude Code
- SA-211: --project 隔離 auto-memory 專案目錄（記憶索引在檔案寫入前更新，待 D-055 修正）
- SA-217: agent-prompt 子命令
- SA-221: auth login/logout/status 登入（模型請求未採用登入憑證，無 /login、/logout）
- SA-255: 啟動畫面歡迎框對齊 Claude Code
- SA-258: 裝置管理登入（managed setting；待 SA-221 完成）
- SA-271: /code-review --stack 堆疊分支審查（待 /code-review 基礎命令 SA-294 完成）

## v0.8.0-rc.8（2026-12-20，BATCH-20261209-2218，部署 00525cb26）
- D-036: MCP 工具實際連線 stdio MCP 伺服器呼叫工具與讀取資源；ommd 結束（含 Ctrl+C、SIGTERM）時一併關閉伺服器子程序
- D-038: tool_result 的 is_error 依工具的結構化結果判定，成功輸出內含 "Error" 字樣不再被誤標為錯誤
- D-048: 模型串流中途的 API 錯誤與空回應會明確顯示錯誤並以非 0 結束，不再以空白回應靜默結束
- D-051: Bash 工具逾時會終止整個行程群組，不再留下孫程序
- D-034: 在 linked worktree 中以 bypass 或 auto 權限模式執行時，可寫入 worktree 以外的路徑（deny 規則仍生效，另一個 linked worktree 仍隔離）
- D-035: 工具被權限設定或 hook 拒絕時，tool_result 標為 is_error=true，stream-json／SDK 能分辨被拒
- D-040: Windows 建置修正，unix 專屬檔案權限碼只在 unix 編譯（無使用者可見變化：Linux 執行檔行為不變）
- SA-176: cleanupPeriodDays 會話保留期：啟動時在背景清除超過保留天數的會話檔
- SA-196: --max-turns 回合上限：-p 預設不限回合，達上限先收尾再以 error_max_turns 結束；說明列在 --help
- D-025: Edit 工具 new_string 引數驗證，修復「Missing or invalid 'new_string'」失誤
- D-026: session/task 對應修復，避免 session 檔案 task 與實際工作目錄不匹配
- D-027: session/task 驗證輔助函式拆出，修復對應邏輯並減少 async_main 行數
- D-028: worktree 隔離 cwd 偵測修復，避免誤封測試存取
- D-032: 在一般 git repo（不是 linked worktree）內不再誤套 worktree 隔離，可以正常讀取 repo 外的檔案
- D-033: 模型請求不再在 30 秒時被切斷，長回應（例如 auto-mode critique）可以完整完成
- D-037: 子代理（Agent 工具）會執行模型要求的工具並回傳結果，不再只發一次請求就以空輸出結束
- SA-008: Memory：讀取 user／project／local 各層 AGENTS.md 並依序注入；某一層讀不到時印出警告、其他層照常載入
- SA-094: Checkpointing/rewind 子命令
- SA-095: Output style 輸出風格切換；`ommd -p "/output-style <風格>"` 在本機切換並寫入 .claude/settings.local.json，不送模型
- SA-097: Vim mode 編輯引擎
- SA-098: Keybindings 子命令與設定
- SA-099: /context 視窗使用量視覺化；終端寬度不足時自動改用列表顯示
- SA-101: Insights 使用模式報告；每次產生帶時間戳的報告副本，逾保留期（cleanupPeriodDays，預設 30 天）的舊報告自動清理
- SA-103: Cloud 功能 --cloud：可用 https://claude.ai/code/<id> 網址附加既有會話；會話不存在、非 claude.ai 網址、空 ID 或格式錯誤時明確報錯並以非 0 結束碼結束
- SA-105: update/upgrade 子命令：檢查與安裝新版，下載顯示進度（REQ-105）
- SA-107: --autocompact 啟動旗標，設定本次 session 的自動壓縮視窗（REQ-107）
- SA-113: /autocompact 指令與 settings autoCompactWindow 設定自動壓縮視窗（REQ-094）
- SA-272: MCP 工具參數級 deny/ask 規則
- SA-273: pluginRedirects 受管理設定：組織可把使用者從某個外掛導向市集中經審核的副本；只讀受管理設定層，原外掛改為停用而不刪除
- D-004: 修復 instance 測試操作真實 herdr 與 root_pane 路徑／ETXTBSY 並行寫入競態（無使用者可見變化）
- D-022: session 接續修復：-c 可選到具名 session，--name 具名 session 不再共用佔位 UUID
- SA-011: 設定檔層級（--settings／--setting-sources 載入與合併多層設定）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-065: doctor 子命令，診斷安裝狀態、設定檔、API 連線；輸出格式對齊 Claude Code，Commit 顯示建置版本、不受目前目錄影響
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-090: setup-token 子命令：從 stdin 或不回顯的終端讀取 moda 簽發的長效憑證，經端點驗證後才寫入；憑證失效時 -p 提示重新執行 setup-token
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-212: --remote-control-client <ADDR> 連線到遠端控制伺服器
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: --include-partial-messages，stream-json 輸出包含原始串流事件
- SA-220: ommd session 子命令
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換
- SA-250: 子代理 system prompt，明確標示子代理身份

### 未通過驗收，待重做
- D-020: 互動模式非法 UTF-8 輸入直接終止 session
- SA-039: forward subagent text（REQ-039）
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-058: --no-chrome 選項
- SA-060: ultrareview 子命令（本機 moda 多代理程式碼審查，尚未實作）
- SA-066: mcp 子命令群組（啟動時不讀 .mcp.json，待 D-052／D-053 修正）
- SA-070: Allowed tools（未完成）
- SA-073: --max-tokens 旗標
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載
- SA-079: --config <path> 載入單一 JSON/YAML 設定檔（REQ-022；與 SA-011 設定層級不同）
- SA-082: 背景會話 REQ-062 其餘行為（--bg 啟動、名稱前綴 attach、stop 後可 --resume、respawn --all）
- SA-083: plugin 子命令群組
- SA-084: auth 子命令族
- SA-086: mcp add/add-json 子命令
- SA-087: auto-mode 子命令群組
- SA-088: import 子命令
- SA-089: purge 子命令
- SA-091: --forward-subagent-text 旗標（stream-json；REQ-071）
- SA-092: update/upgrade 下載完整性驗證、原子替換與失敗不毀損安裝（REQ-072），基本 update/upgrade 見 SA-105
- SA-093: Sandbox 子命令與讀取限制規則
- SA-096: Status line 與 /statusline（狀態列未提供 context 使用量欄位）
- SA-100: /usage /cost /stats 用量與花費（受管理計價係數未套用）
- SA-102: install 指令安裝 Claude Code 原生建置
- SA-104: 背景會話管理子命令 agents/attach/logs/stop/rm/respawn（logs 未輸出內容、attach 未接上會話）
- SA-110: /goal 完成條件迴圈（目標未寫入會話，續接後遺失）
- SA-111: Session recap /recap（自動摘要未接上觸發時機）
- SA-117: accept-program 子命令（核准結果未被其他路徑讀取）
- SA-118: Interrupt hook event（中斷時未觸發 hook）
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-201: 大段貼上折疊（paste collapsing）
- SA-202: agent loop 對齊
- SA-203: plan mode 完整語意
- SA-210: 互動佈局對齊 Claude Code
- SA-211: --project 隔離 auto-memory 專案目錄（記憶索引在檔案寫入前更新，待 D-055 修正）
- SA-217: agent-prompt 子命令
- SA-221: auth login/logout/status 登入（模型請求未採用登入憑證，無 /login、/logout）
- SA-255: 啟動畫面歡迎框對齊 Claude Code
- SA-258: 裝置管理登入（managed setting；待 SA-221 完成）
- SA-271: /code-review --stack 堆疊分支審查（待 /code-review 基礎命令 SA-294 完成）

## v0.8.0-rc.7（2026-12-20，BATCH-20261209-2218，部署 82b21a054）
- D-034: 在 linked worktree 中以 bypass 或 auto 權限模式執行時，可寫入 worktree 以外的路徑（deny 規則仍生效，另一個 linked worktree 仍隔離）
- D-035: 工具被權限設定或 hook 拒絕時，tool_result 標為 is_error=true，stream-json／SDK 能分辨被拒
- D-040: Windows 建置修正，unix 專屬檔案權限碼只在 unix 編譯（無使用者可見變化：Linux 執行檔行為不變）
- SA-176: cleanupPeriodDays 會話保留期：啟動時在背景清除超過保留天數的會話檔
- SA-196: --max-turns 回合上限：-p 預設不限回合，達上限先收尾再以 error_max_turns 結束；說明列在 --help
- D-025: Edit 工具 new_string 引數驗證，修復「Missing or invalid 'new_string'」失誤
- D-026: session/task 對應修復，避免 session 檔案 task 與實際工作目錄不匹配
- D-027: session/task 驗證輔助函式拆出，修復對應邏輯並減少 async_main 行數
- D-028: worktree 隔離 cwd 偵測修復，避免誤封測試存取
- D-032: 在一般 git repo（不是 linked worktree）內不再誤套 worktree 隔離，可以正常讀取 repo 外的檔案
- D-033: 模型請求不再在 30 秒時被切斷，長回應（例如 auto-mode critique）可以完整完成
- D-037: 子代理（Agent 工具）會執行模型要求的工具並回傳結果，不再只發一次請求就以空輸出結束
- SA-008: Memory：讀取 user／project／local 各層 AGENTS.md 並依序注入；某一層讀不到時印出警告、其他層照常載入
- SA-094: Checkpointing/rewind 子命令
- SA-095: Output style 輸出風格切換；`ommd -p "/output-style <風格>"` 在本機切換並寫入 .claude/settings.local.json，不送模型
- SA-097: Vim mode 編輯引擎
- SA-098: Keybindings 子命令與設定
- SA-099: /context 視窗使用量視覺化；終端寬度不足時自動改用列表顯示
- SA-101: Insights 使用模式報告；每次產生帶時間戳的報告副本，逾保留期（cleanupPeriodDays，預設 30 天）的舊報告自動清理
- SA-103: Cloud 功能 --cloud：可用 https://claude.ai/code/<id> 網址附加既有會話；會話不存在、非 claude.ai 網址、空 ID 或格式錯誤時明確報錯並以非 0 結束碼結束
- SA-105: update/upgrade 子命令：檢查與安裝新版，下載顯示進度（REQ-105）
- SA-107: --autocompact 啟動旗標，設定本次 session 的自動壓縮視窗（REQ-107）
- SA-113: /autocompact 指令與 settings autoCompactWindow 設定自動壓縮視窗（REQ-094）
- SA-272: MCP 工具參數級 deny/ask 規則
- SA-273: pluginRedirects 受管理設定：組織可把使用者從某個外掛導向市集中經審核的副本；只讀受管理設定層，原外掛改為停用而不刪除
- D-004: 修復 instance 測試操作真實 herdr 與 root_pane 路徑／ETXTBSY 並行寫入競態（無使用者可見變化）
- D-022: session 接續修復：-c 可選到具名 session，--name 具名 session 不再共用佔位 UUID
- SA-011: 設定檔層級（--settings／--setting-sources 載入與合併多層設定）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-065: doctor 子命令，診斷安裝狀態、設定檔、API 連線；輸出格式對齊 Claude Code，Commit 顯示建置版本、不受目前目錄影響
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-090: setup-token 子命令：從 stdin 或不回顯的終端讀取 moda 簽發的長效憑證，經端點驗證後才寫入；憑證失效時 -p 提示重新執行 setup-token
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-212: --remote-control-client <ADDR> 連線到遠端控制伺服器
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: --include-partial-messages，stream-json 輸出包含原始串流事件
- SA-220: ommd session 子命令
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換
- SA-250: 子代理 system prompt，明確標示子代理身份

### 未通過驗收，待重做
- D-020: 互動模式非法 UTF-8 輸入直接終止 session
- D-036: MCP 工具連線 MCP 伺服器（驗收未通過，修正重做中）
- SA-039: forward subagent text（REQ-039）
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-058: --no-chrome 選項
- SA-060: ultrareview 子命令（本機 moda 多代理程式碼審查，尚未實作）
- SA-066: mcp 子命令群組（啟動時不讀 .mcp.json，待 D-052／D-053 修正）
- SA-070: Allowed tools（未完成）
- SA-073: --max-tokens 旗標
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載
- SA-079: --config <path> 載入單一 JSON/YAML 設定檔（REQ-022；與 SA-011 設定層級不同）
- SA-082: 背景會話 REQ-062 其餘行為（--bg 啟動、名稱前綴 attach、stop 後可 --resume、respawn --all）
- SA-083: plugin 子命令群組
- SA-084: auth 子命令族
- SA-086: mcp add/add-json 子命令
- SA-087: auto-mode 子命令群組
- SA-088: import 子命令
- SA-089: purge 子命令
- SA-091: --forward-subagent-text 旗標（stream-json；REQ-071）
- SA-092: update/upgrade 下載完整性驗證、原子替換與失敗不毀損安裝（REQ-072），基本 update/upgrade 見 SA-105
- SA-093: Sandbox 子命令與讀取限制規則
- SA-096: Status line 與 /statusline（狀態列未提供 context 使用量欄位）
- SA-100: /usage /cost /stats 用量與花費（受管理計價係數未套用）
- SA-102: install 指令安裝 Claude Code 原生建置
- SA-104: 背景會話管理子命令 agents/attach/logs/stop/rm/respawn（logs 未輸出內容、attach 未接上會話）
- SA-110: /goal 完成條件迴圈（目標未寫入會話，續接後遺失）
- SA-111: Session recap /recap（自動摘要未接上觸發時機）
- SA-117: accept-program 子命令（核准結果未被其他路徑讀取）
- SA-118: Interrupt hook event（中斷時未觸發 hook）
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-201: 大段貼上折疊（paste collapsing）
- SA-202: agent loop 對齊
- SA-203: plan mode 完整語意
- SA-210: 互動佈局對齊 Claude Code
- SA-211: --project 隔離 auto-memory 專案目錄（記憶索引在檔案寫入前更新，待 D-055 修正）
- SA-217: agent-prompt 子命令
- SA-221: auth login/logout/status 登入（模型請求未採用登入憑證，無 /login、/logout）
- SA-255: 啟動畫面歡迎框對齊 Claude Code
- SA-258: 裝置管理登入（managed setting；待 SA-221 完成）
- SA-271: /code-review --stack 堆疊分支審查（待 /code-review 基礎命令 SA-294 完成）

## v0.8.0-rc.6（2026-12-20，BATCH-20261209-2218，部署 c01e74c31）
- D-025: Edit 工具 new_string 引數驗證，修復「Missing or invalid 'new_string'」失誤
- D-026: session/task 對應修復，避免 session 檔案 task 與實際工作目錄不匹配
- D-027: session/task 驗證輔助函式拆出，修復對應邏輯並減少 async_main 行數
- D-028: worktree 隔離 cwd 偵測修復，避免誤封測試存取
- D-032: 在一般 git repo（不是 linked worktree）內不再誤套 worktree 隔離，可以正常讀取 repo 外的檔案
- D-033: 模型請求不再在 30 秒時被切斷，長回應（例如 auto-mode critique）可以完整完成
- D-036: MCP 工具實際連線 MCP 伺服器呼叫工具與讀取資源，不再一律回「no MCP transport is implemented」
- D-037: 子代理（Agent 工具）會執行模型要求的工具並回傳結果，不再只發一次請求就以空輸出結束
- SA-008: Memory：讀取 user／project／local 各層 AGENTS.md 並依序注入；某一層讀不到時印出警告、其他層照常載入
- SA-094: Checkpointing/rewind 子命令
- SA-095: Output style 輸出風格切換；`ommd -p "/output-style <風格>"` 在本機切換並寫入 .claude/settings.local.json，不送模型
- SA-096: Status line 設定與 /statusline 斜線指令（settings 正確讀取 statusLine 區段）
- SA-097: Vim mode 編輯引擎
- SA-098: Keybindings 子命令與設定
- SA-099: /context 視窗使用量視覺化；終端寬度不足時自動改用列表顯示
- SA-100: /usage /cost /stats 用量與花費斜線命令
- SA-101: Insights 使用模式報告；每次產生帶時間戳的報告副本，逾保留期（cleanupPeriodDays，預設 30 天）的舊報告自動清理
- SA-103: Cloud 功能 --cloud：可用 https://claude.ai/code/<id> 網址附加既有會話；會話不存在、非 claude.ai 網址、空 ID 或格式錯誤時明確報錯並以非 0 結束碼結束
- SA-104: 背景會話管理子命令 agents/attach/logs/stop/rm/respawn
- SA-105: update/upgrade 子命令：檢查與安裝新版，下載顯示進度（REQ-105）
- SA-107: --autocompact 啟動旗標，設定本次 session 的自動壓縮視窗（REQ-107）
- SA-110: /goal 完成條件迴圈
- SA-111: Session recap /recap
- SA-113: /autocompact 指令與 settings autoCompactWindow 設定自動壓縮視窗（REQ-094）
- SA-117: accept-program 子命令
- SA-118: Interrupt hook event
- SA-272: MCP 工具參數級 deny/ask 規則
- SA-273: pluginRedirects 受管理設定：組織可把使用者從某個外掛導向市集中經審核的副本；只讀受管理設定層，原外掛改為停用而不刪除
- D-004: 修復 instance 測試操作真實 herdr 與 root_pane 路徑／ETXTBSY 並行寫入競態（無使用者可見變化）
- D-022: session 接續修復：-c 可選到具名 session，--name 具名 session 不再共用佔位 UUID
- SA-011: 設定檔層級（--settings／--setting-sources 載入與合併多層設定）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-065: doctor 子命令，診斷安裝狀態、設定檔、API 連線
- SA-066: mcp 子命令群組，完整 MCP 伺服器生命週期管理
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-090: setup-token 子命令：從 stdin 或不回顯的終端讀取 moda 簽發的長效憑證，經端點驗證後才寫入；憑證失效時 -p 提示重新執行 setup-token
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-211: --project <PROJECT> 選項，隔離 auto-memory 專案目錄
- SA-212: --remote-control-client <ADDR> 連線到遠端控制伺服器
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: --include-partial-messages，stream-json 輸出包含原始串流事件
- SA-220: ommd session 子命令
- SA-221: 登入功能（auth login/logout/status）
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換
- SA-250: 子代理 system prompt，明確標示子代理身份
- SA-258: 裝置管理登入（managed setting）

### 未通過驗收，待重做
- D-020: 互動模式非法 UTF-8 輸入直接終止 session
- SA-039: forward subagent text（REQ-039）
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-058: --no-chrome 選項
- SA-060: ultrareview 子命令（本機 moda 多代理程式碼審查，尚未實作）
- SA-070: Allowed tools（未完成）
- SA-073: --max-tokens 旗標
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載
- SA-079: --config <path> 載入單一 JSON/YAML 設定檔（REQ-022；與 SA-011 設定層級不同）
- SA-082: 背景會話 REQ-062 其餘行為（--bg 啟動、名稱前綴 attach、stop 後可 --resume、respawn --all），本版 agents/attach/logs/stop/rm/respawn 基本子命令見 SA-104
- SA-083: plugin 子命令群組
- SA-084: auth 子命令族
- SA-086: mcp add/add-json 子命令
- SA-087: auto-mode 子命令群組
- SA-088: import 子命令
- SA-089: purge 子命令
- SA-091: --forward-subagent-text 旗標（stream-json；REQ-071）
- SA-092: update/upgrade 下載完整性驗證、原子替換與失敗不毀損安裝（REQ-072），基本 update/upgrade 見 SA-105
- SA-093: Sandbox 子命令與讀取限制規則
- SA-102: install 指令安裝 Claude Code 原生建置
- SA-176: cleanupPeriodDays 會話保留期清除
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-201: 大段貼上折疊（paste collapsing）
- SA-202: agent loop 對齊
- SA-203: plan mode 完整語意
- SA-210: 互動佈局對齊 Claude Code
- SA-217: agent-prompt 子命令
- SA-255: 啟動畫面歡迎框對齊 Claude Code
- SA-271: /code-review --stack 堆疊分支審查（待 /code-review 基礎命令 SA-294 完成）

## v0.8.0-rc.5（2026-12-20，BATCH-20261209-2218，部署 8c0ebc370）
- D-025: Edit 工具 new_string 引數驗證，修復「Missing or invalid 'new_string'」失誤
- D-026: session/task 對應修復，避免 session 檔案 task 與實際工作目錄不匹配
- D-027: session/task 驗證輔助函式拆出，修復對應邏輯並減少 async_main 行數
- D-028: worktree 隔離 cwd 偵測修復，避免誤封測試存取
- D-032: 在一般 git repo（不是 linked worktree）內不再誤套 worktree 隔離，可以正常讀取 repo 外的檔案
- D-033: 模型請求不再在 30 秒時被切斷，長回應（例如 auto-mode critique）可以完整完成
- SA-008: Memory：讀取 user／project／local 各層 AGENTS.md 並依序注入；某一層讀不到時印出警告、其他層照常載入
- SA-094: Checkpointing/rewind 子命令
- SA-095: Output style 輸出風格切換；`ommd -p "/output-style <風格>"` 在本機切換並寫入 .claude/settings.local.json，不送模型
- SA-096: Status line 設定與 /statusline 斜線指令（settings 正確讀取 statusLine 區段）
- SA-097: Vim mode 編輯引擎
- SA-098: Keybindings 子命令與設定
- SA-099: /context 視窗使用量視覺化；終端寬度不足時自動改用列表顯示
- SA-100: /usage /cost /stats 用量與花費斜線命令
- SA-101: Insights 使用模式報告；每次產生帶時間戳的報告副本，逾保留期（cleanupPeriodDays，預設 30 天）的舊報告自動清理
- SA-103: Cloud 功能 --cloud：可用 https://claude.ai/code/<id> 網址附加既有會話；會話不存在、非 claude.ai 網址、空 ID 或格式錯誤時明確報錯並以非 0 結束碼結束
- SA-104: 背景會話管理子命令 agents/attach/logs/stop/rm/respawn
- SA-105: update/upgrade 子命令：檢查與安裝新版，下載顯示進度（REQ-105）
- SA-107: --autocompact 啟動旗標，設定本次 session 的自動壓縮視窗（REQ-107）
- SA-110: /goal 完成條件迴圈
- SA-111: Session recap /recap
- SA-113: /autocompact 指令與 settings autoCompactWindow 設定自動壓縮視窗（REQ-094）
- SA-117: accept-program 子命令
- SA-118: Interrupt hook event
- SA-272: MCP 工具參數級 deny/ask 規則
- SA-273: pluginRedirects 受管理設定：組織可把使用者從某個外掛導向市集中經審核的副本；只讀受管理設定層，原外掛改為停用而不刪除
- D-004: 修復 instance 測試操作真實 herdr 與 root_pane 路徑／ETXTBSY 並行寫入競態（無使用者可見變化）
- D-022: session 接續修復：-c 可選到具名 session，--name 具名 session 不再共用佔位 UUID
- SA-011: 設定檔層級（--settings／--setting-sources 載入與合併多層設定）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-065: doctor 子命令，診斷安裝狀態、設定檔、API 連線
- SA-066: mcp 子命令群組，完整 MCP 伺服器生命週期管理
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-090: setup-token 子命令：從 stdin 或不回顯的終端讀取 moda 簽發的長效憑證，經端點驗證後才寫入；憑證失效時 -p 提示重新執行 setup-token
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-211: --project <PROJECT> 選項，隔離 auto-memory 專案目錄
- SA-212: --remote-control-client <ADDR> 連線到遠端控制伺服器
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: --include-partial-messages，stream-json 輸出包含原始串流事件
- SA-220: ommd session 子命令
- SA-221: 登入功能（auth login/logout/status）
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換
- SA-250: 子代理 system prompt，明確標示子代理身份
- SA-258: 裝置管理登入（managed setting）

### 未通過驗收，待重做
- D-020: 互動模式非法 UTF-8 輸入直接終止 session
- SA-039: forward subagent text（REQ-039）
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-058: --no-chrome 選項
- SA-060: ultrareview 子命令（本機 moda 多代理程式碼審查，尚未實作）
- SA-070: Allowed tools（未完成）
- SA-073: --max-tokens 旗標
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載
- SA-079: --config <path> 載入單一 JSON/YAML 設定檔（REQ-022；與 SA-011 設定層級不同）
- SA-082: 背景會話 REQ-062 其餘行為（--bg 啟動、名稱前綴 attach、stop 後可 --resume、respawn --all），本版 agents/attach/logs/stop/rm/respawn 基本子命令見 SA-104
- SA-083: plugin 子命令群組
- SA-084: auth 子命令族
- SA-086: mcp add/add-json 子命令
- SA-087: auto-mode 子命令群組
- SA-088: import 子命令
- SA-089: purge 子命令
- SA-091: --forward-subagent-text 旗標（stream-json；REQ-071）
- SA-092: update/upgrade 下載完整性驗證、原子替換與失敗不毀損安裝（REQ-072），基本 update/upgrade 見 SA-105
- SA-093: Sandbox 子命令與讀取限制規則
- SA-102: install 指令安裝 Claude Code 原生建置
- SA-176: cleanupPeriodDays 會話保留期清除
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-201: 大段貼上折疊（paste collapsing）
- SA-202: agent loop 對齊
- SA-203: plan mode 完整語意
- SA-210: 互動佈局對齊 Claude Code
- SA-217: agent-prompt 子命令
- SA-255: 啟動畫面歡迎框對齊 Claude Code
- SA-271: /code-review --stack 堆疊分支審查（待 /code-review 基礎命令 SA-294 完成）

## v0.8.0-rc.4（2026-12-20，BATCH-20261209-2218，部署 ad6ab4dfb）
- D-025: Edit 工具 new_string 引數驗證，修復「Missing or invalid 'new_string'」失誤
- D-026: session/task 對應修復，避免 session 檔案 task 與實際工作目錄不匹配
- D-027: session/task 驗證輔助函式拆出，修復對應邏輯並減少 async_main 行數
- D-028: worktree 隔離 cwd 偵測修復，避免誤封測試存取
- SA-008: Memory：讀取 user／project／local 各層 AGENTS.md 並依序注入；某一層讀不到時印出警告、其他層照常載入
- SA-094: Checkpointing/rewind 子命令
- SA-095: Output style 輸出風格切換；`ommd -p "/output-style <風格>"` 在本機切換並寫入 .claude/settings.local.json，不送模型
- SA-096: Status line 設定與 /statusline 斜線指令（settings 正確讀取 statusLine 區段）
- SA-097: Vim mode 編輯引擎
- SA-098: Keybindings 子命令與設定
- SA-099: /context 視窗使用量視覺化；終端寬度不足時自動改用列表顯示
- SA-100: /usage /cost /stats 用量與花費斜線命令
- SA-101: Insights 使用模式報告；每次產生帶時間戳的報告副本，逾保留期（cleanupPeriodDays，預設 30 天）的舊報告自動清理
- SA-104: 背景會話管理子命令 agents/attach/logs/stop/rm/respawn
- SA-105: update/upgrade 子命令：檢查與安裝新版，下載顯示進度（REQ-105）
- SA-107: --autocompact 啟動旗標，設定本次 session 的自動壓縮視窗（REQ-107）
- SA-110: /goal 完成條件迴圈
- SA-111: Session recap /recap
- SA-113: /autocompact 指令與 settings autoCompactWindow 設定自動壓縮視窗（REQ-094）
- SA-117: accept-program 子命令
- SA-118: Interrupt hook event
- SA-272: MCP 工具參數級 deny/ask 規則
- D-004: 修復 instance 測試操作真實 herdr 與 root_pane 路徑／ETXTBSY 並行寫入競態（無使用者可見變化）
- D-022: session 接續修復：-c 可選到具名 session，--name 具名 session 不再共用佔位 UUID
- SA-011: 設定檔層級（--settings／--setting-sources 載入與合併多層設定）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-060: ultrareview 功能，提供程式碼審查回饋
- SA-065: doctor 子命令，診斷安裝狀態、設定檔、API 連線
- SA-066: mcp 子命令群組，完整 MCP 伺服器生命週期管理
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-090: setup-token 子命令，長效認證 token
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-211: --project <PROJECT> 選項，隔離 auto-memory 專案目錄
- SA-212: --remote-control-client <ADDR> 連線到遠端控制伺服器
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: --include-partial-messages，stream-json 輸出包含原始串流事件
- SA-220: ommd session 子命令
- SA-221: 登入功能（auth login/logout/status）
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換
- SA-250: 子代理 system prompt，明確標示子代理身份
- SA-258: 裝置管理登入（managed setting）

### 未通過驗收，待重做
- D-020: 互動模式非法 UTF-8 輸入直接終止 session
- SA-039: forward subagent text（REQ-039）
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-058: --no-chrome 選項
- SA-070: Allowed tools（未完成）
- SA-073: --max-tokens 旗標
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載
- SA-079: --config <path> 載入單一 JSON/YAML 設定檔（REQ-022；與 SA-011 設定層級不同）
- SA-082: 背景會話 REQ-062 其餘行為（--bg 啟動、名稱前綴 attach、stop 後可 --resume、respawn --all），本版 agents/attach/logs/stop/rm/respawn 基本子命令見 SA-104
- SA-083: plugin 子命令群組
- SA-084: auth 子命令族
- SA-086: mcp add/add-json 子命令
- SA-087: auto-mode 子命令群組
- SA-088: import 子命令
- SA-089: purge 子命令
- SA-091: --forward-subagent-text 旗標（stream-json；REQ-071）
- SA-092: update/upgrade 下載完整性驗證、原子替換與失敗不毀損安裝（REQ-072），基本 update/upgrade 見 SA-105
- SA-093: Sandbox 子命令與讀取限制規則
- SA-102: install 指令安裝 Claude Code 原生建置
- SA-103: Cloud 功能 --cloud 引數（https://claude.ai/code/<id> 網址附加既有會話、無效 ID／網址報錯）
- SA-176: cleanupPeriodDays 會話保留期清除
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-201: 大段貼上折疊（paste collapsing）
- SA-202: agent loop 對齊
- SA-203: plan mode 完整語意
- SA-210: 互動佈局對齊 Claude Code
- SA-217: agent-prompt 子命令
- SA-255: 啟動畫面歡迎框對齊 Claude Code
- SA-271: /code-review --stack 堆疊分支審查（待 /code-review 基礎命令 SA-294 完成）
- SA-273: pluginRedirects 受管理設定

## v0.8.0-rc.3（2026-12-20，BATCH-20261209-2218，部署 c5ad76799）
- D-025: Edit 工具 new_string 引數驗證，修復「Missing or invalid 'new_string'」失誤
- D-026: session/task 對應修復，避免 session 檔案 task 與實際工作目錄不匹配
- D-027: session/task 驗證輔助函式拆出，修復對應邏輯並減少 async_main 行數
- D-028: worktree 隔離 cwd 偵測修復，避免誤封測試存取
- SA-008: Memory，ommd 讀取 AGENTS.md 而非 CLAUDE.md
- SA-094: Checkpointing/rewind 子命令
- SA-095: Output style 輸出風格切換；另含 /copy [N] 斜線命令，複製助手回應到剪貼簿
- SA-096: Status line 設定與 /statusline 斜線指令（settings 正確讀取 statusLine 區段）
- SA-097: Vim mode 編輯引擎
- SA-098: Keybindings 子命令與設定
- SA-099: /context 視窗使用量視覺化
- SA-100: /usage /cost /stats 用量與花費斜線命令
- SA-101: Insights 使用模式報告
- SA-102: install 指令安裝 Claude Code 原生建置
- SA-103: Cloud 功能 --cloud 引數
- SA-104: 背景會話管理子命令 agents/attach/logs/stop/rm/respawn
- SA-105: update/upgrade 子命令：檢查與安裝新版，下載顯示進度（REQ-105）
- SA-107: --autocompact 啟動旗標，設定本次 session 的自動壓縮視窗（REQ-107）
- SA-110: /goal 完成條件迴圈
- SA-111: Session recap /recap
- SA-113: /autocompact 指令與 settings autoCompactWindow 設定自動壓縮視窗（REQ-094）
- SA-117: accept-program 子命令
- SA-118: Interrupt hook event
- SA-176: cleanupPeriodDays 會話保留期清除
- SA-271: /code-review --stack 堆疊分支審查
- SA-272: MCP 工具參數級 deny/ask 規則
- SA-273: pluginRedirects 受管理設定
- D-004: 修復 instance 測試操作真實 herdr 與 root_pane 路徑／ETXTBSY 並行寫入競態（無使用者可見變化）
- D-022: session 接續修復：-c 可選到具名 session，--name 具名 session 不再共用佔位 UUID
- SA-011: 設定檔層級（--settings／--setting-sources 載入與合併多層設定）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-060: ultrareview 功能，提供程式碼審查回饋
- SA-065: doctor 子命令，診斷安裝狀態、設定檔、API 連線
- SA-066: mcp 子命令群組，完整 MCP 伺服器生命週期管理
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-090: setup-token 子命令，長效認證 token
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-211: --project <PROJECT> 選項，隔離 auto-memory 專案目錄
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: --include-partial-messages，stream-json 輸出包含原始串流事件
- SA-220: ommd session 子命令
- SA-221: 登入功能（auth login/logout/status）
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換
- SA-250: 子代理 system prompt，明確標示子代理身份
- SA-258: 裝置管理登入（managed setting）

### 未通過驗收，待重做
- D-020: 互動模式非法 UTF-8 輸入直接終止 session
- SA-039: forward subagent text（REQ-039）
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-058: --no-chrome 選項
- SA-070: Allowed tools（未完成）
- SA-073: --max-tokens 旗標
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載
- SA-079: --config <path> 載入單一 JSON/YAML 設定檔（REQ-022；與 SA-011 設定層級不同）
- SA-082: 背景會話 REQ-062 其餘行為（--bg 啟動、名稱前綴 attach、stop 後可 --resume、respawn --all），本版 agents/attach/logs/stop/rm/respawn 基本子命令見 SA-104
- SA-083: plugin 子命令群組
- SA-084: auth 子命令族
- SA-086: mcp add/add-json 子命令
- SA-087: auto-mode 子命令群組
- SA-088: import 子命令
- SA-089: purge 子命令
- SA-091: --forward-subagent-text 旗標（stream-json；REQ-071）
- SA-092: update/upgrade 下載完整性驗證、原子替換與失敗不毀損安裝（REQ-072），基本 update/upgrade 見 SA-105
- SA-093: Sandbox 子命令與讀取限制規則
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-201: 大段貼上折疊（paste collapsing）
- SA-202: agent loop 對齊
- SA-203: plan mode 完整語意
- SA-210: 互動佈局對齊 Claude Code
- SA-217: agent-prompt 子命令
- SA-255: 啟動畫面歡迎框對齊 Claude Code

## v0.8.0-rc.2（2026-12-19，BATCH-20261209-2218，部署 ea688b711）
- D-025: Edit 工具 new_string 引數驗證，修復「Missing or invalid 'new_string'」失誤
- D-026: session/task 對應修復，避免 session 檔案 task 與實際工作目錄不匹配
- D-027: session/task 驗證輔助函式拆出，修復對應邏輯並減少 async_main 行數
- D-028: worktree 隔離 cwd 偵測修復，避免誤封測試存取
- SA-008: Memory，ommd 讀取 AGENTS.md 而非 CLAUDE.md
- SA-096: Status line 設定與 /statusline 斜線指令
- SA-097: Vim mode 編輯引擎
- SA-098: Keybindings 子命令與設定
- SA-099: /context 視窗使用量視覺化
- SA-100: /usage /cost /stats 用量與花費斜線命令
- SA-101: Insights 使用模式報告
- SA-102: install 指令安裝 Claude Code 原生建置
- SA-103: Cloud 功能 --cloud 引數
- SA-104: 背景會話管理子命令 agents/attach/logs/stop/rm/respawn
- SA-105: update/upgrade 子命令下載顯示進度
- SA-107: /autocompact 自動壓縮視窗
- SA-110: /goal 完成條件迴圈
- SA-111: Session recap /recap
- SA-117: accept-program 子命令
- SA-118: Interrupt hook event
- SA-176: cleanupPeriodDays 會話保留期清除
- SA-271: /code-review --stack 堆疊分支審查
- SA-272: MCP 工具參數級 deny/ask 規則
- SA-273: pluginRedirects 受管理設定

### 未通過驗收，待重做
- SA-094: Checkpointing/rewind 子命令
- SA-095: Output style 輸出風格切換
- SA-113: Auto-compact window /autocompact

## v0.8.0-rc.1（2026-12-19，BATCH-20261209-2218，部署 106ba9f35）
- D-025: Edit 工具 new_string 引數驗證，修復「Missing or invalid 'new_string'」失誤
- D-026: session/task 對應修復，避免 session 檔案 task 與實際工作目錄不匹配
- D-027: session/task 驗證輔助函式拆出，修復對應邏輯並減少 async_main 行數
- D-028: worktree 隔離 cwd 偵測修復，避免誤封測試存取
- SA-008: Memory，ommd 讀取 AGENTS.md 而非 CLAUDE.md
- SA-096: Status line 設定與 /statusline 斜線指令
- SA-097: Vim mode 編輯引擎
- SA-098: Keybindings 子命令與設定
- SA-099: /context 視窗使用量視覺化
- SA-100: /usage /cost /stats 用量與花費斜線命令
- SA-101: Insights 使用模式報告
- SA-102: install 指令安裝 Claude Code 原生建置
- SA-103: Cloud 功能 --cloud 引數
- SA-104: 背景會話管理子命令 agents/attach/logs/stop/rm/respawn
- SA-105: update/upgrade 子命令下載顯示進度
- SA-107: /autocompact 自動壓縮視窗
- SA-110: /goal 完成條件迴圈
- SA-111: Session recap /recap
- SA-117: accept-program 子命令
- SA-118: Interrupt hook event
- SA-176: cleanupPeriodDays 會話保留期清除
- SA-271: /code-review --stack 堆疊分支審查
- SA-272: MCP 工具參數級 deny/ask 規則
- SA-273: pluginRedirects 受管理設定

### 未通過驗收，待重做
- SA-039: forward subagent text
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-058: --no-chrome 選項，隱藏瀏覽器 Chrome 桌面整合
- SA-065: claude doctor 子命令，診斷 Claude Code 安裝狀態、設定檔、API 連線
- SA-066: claude mcp 子命令群組，完整 MCP 伺服器生命週期管理
- SA-073: --max-tokens 旗標，控制模型輸出上限
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載（重試、SHA256 驗證）
- SA-079: --config 設定檔旗標，載入自訂設定
- SA-082: 背景工作階段指令（agents/attach/logs/stop/rm/respawn）--bg
- SA-083: plugin 子命令群組（install/list/enable/disable/uninstall）
- SA-084: auth 子命令族（--email/--sso/--console/--json/--text）
- SA-085: doctor 子命令，輸出安裝健康診斷報告
- SA-086: mcp add/add-json 子命令，新增 MCP 伺服器
- SA-087: auto-mode 子命令群組（config/defaults/critique/reset）
- SA-088: import 子命令（codex/gemini/cursor，--dry-run，-y/--yes）
- SA-094: Checkpointing/rewind 子命令
- SA-095: Output style 輸出風格切換
- SA-113: Auto-compact window /autocompact
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-202: agent loop 對齊（與 Claude Code 行為一致）
- SA-210: 互動佈局對齊 Claude Code
- SA-214: 會話暫存目錄（scratchpad directory）
- SA-217: agent-prompt 子命令，向特定代理發送提示詞
- SA-255: 啟動畫面歡迎框對齊 Claude Code

### 含前版任務
- D-004: 修復 instance 測試操作真實 herdr 與 root_pane 路徑／ETXTBSY 並行寫入競態缺陷（整合測試 9/9）
- D-022: session 接續雙缺陷：-c 永遠選不到具名 session、--name 具名 session 全部共用佔位 UUID
- SA-011: --config layers 設定檔層級
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-060: ultrareview 功能，提供程式碼審查回饋
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-089: ommd purge [path] 子命令
- SA-090: setup-token 子命令，長效認證 token
- SA-093: Sandbox 子命令與 sandbox 讀取限制規則
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-203: plan mode 完整語意（EnterPlanMode/ExitPlanMode/plan 檔/審批切換）
- SA-211: --project <PROJECT> 選項，隔離 auto-memory 專案目錄
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: 工具使用政策，引導模型優先使用專用工具
- SA-220: ommd session 子命令
- SA-221: ommd 登入功能（auth login/logout/status）
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換（保險絲標記為密碼分析）
- SA-250: 子代理 system prompt，明確標示子代理身份
- SA-258: 裝置管理登入（managed setting）

## v0.7.0-rc.4（2026-12-18，BATCH-20261218-0404，部署 236be0e5b）
- D-004: instance 測試操作真實 herdr（建 swe-999 tab、對 lead 打 moda/esc）
- D-020: 互動模式非法 UTF-8 輸入直接終止 session（修復中）
- D-022: session 接續雙缺陷：-c 永遠選不到具名 session、--name 具名 session 全部共用佔位 UUID（修復中）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-060: ultrareview 功能，提供程式碼審查回饋
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-084: auth 子命令族（--email/--sso/--console/--json/--text）
- SA-093: Sandbox 子命令與 sandbox 讀取限制規則
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-214: 會話暫存目錄（scratchpad directory）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: 工具使用政策，引導模型優先使用專用工具
- SA-217: agent-prompt 子命令，向特定代理發送提示詞
- SA-220: ommd session 子命令
- SA-221: ommd 登入功能（auth login/logout/status）
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換（保險絲標記為密碼分析）
- SA-250: 子代理 system prompt，明確標示子代理身份
- SA-255: 啟動畫面歡迎框對齊 Claude Code
- SA-258: 裝置管理登入（managed setting）

### 未通過驗收，待重做
- SA-039: forward subagent text
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-058: --no-chrome 選項，隱藏瀏覽器 Chrome 桌面整合
- SA-065: claude doctor 子命令，診斷 Claude Code 安裝狀態、設定檔、API 連線
- SA-066: claude mcp 子命令群組，完整 MCP 伺服器生命週期管理
- SA-073: --max-tokens 旗標，控制模型輸出上限
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載（重試、SHA256 驗證）
- SA-079: --config 設定檔旗標，載入自訂設定
- SA-082: 背景工作階段指令（agents/attach/logs/stop/rm/respawn）--bg
- SA-083: plugin 子命令群組（install/list/enable/disable/uninstall）
- SA-085: doctor 子命令，輸出安裝健康診斷報告
- SA-086: mcp add/add-json 子命令，新增 MCP 伺服器
- SA-087: auto-mode 子命令群組（config/defaults/critique/reset）
- SA-088: import 子命令（codex/gemini/cursor，--dry-run，-y/--yes）
- SA-089: ommd purge [path] 子命令
- SA-090: setup-token 子命令，長效認證 token
- SA-091: --forward-subagent-text 旗標（stream-json）
- SA-092: update/upgrade 子命令
- SA-201: 大段貼上折疊（paste collapsing；>800 字元或 >3 行）
- SA-202: agent loop 對齊（與 Claude Code 行為一致）
- SA-203: plan mode 完整語意（EnterPlanMode/ExitPlanMode/plan 檔/審批切換）
- SA-211: --project <PROJECT> 選項，隔離 auto-memory 專案目錄

### 含前版任務
- SA-011: --config layers 設定檔層級

## v0.7.0-rc.3（2026-12-18，BATCH-20261218-0403，部署 2c428478a）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-060: ultrareview 功能，提供程式碼審查回饋
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-093: Sandbox 子命令與 sandbox 讀取限制規則
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-214: 會話暫存目錄（scratchpad directory）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: 工具使用政策，引導模型優先使用專用工具
- SA-217: agent-prompt 子命令，向特定代理發送提示詞
- SA-220: ommd session 子命令
- SA-221: ommd 登入功能（auth login/logout/status）
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換（保險絲標記為密碼分析）
- SA-250: 子代理 system prompt，明確標示子代理身份
- SA-255: 啟動畫面歡迎框對齊 Claude Code
- SA-258: 裝置管理登入（managed setting）

### 未通過驗收，待重做
- D-004: instance 測試操作真實 herdr（建 swe-999 tab、對 lead 打 moda/esc）
- D-020: 互動模式非法 UTF-8 輸入直接終止 session（修復中）
- D-022: session 接續雙缺陷：-c 永遠選不到具名 session、--name 具名 session 全部共用佔位 UUID（修復中）
- SA-058: --no-chrome 選項，隱藏瀏覽器 Chrome 桌面整合
- SA-065: claude doctor 子命令，診斷 Claude Code 安裝狀態、設定檔、API 連線
- SA-066: claude mcp 子命令群組，完整 MCP 伺服器生命週期管理
- SA-073: --max-tokens 旗標，控制模型輸出上限
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載（重試、SHA256 驗證）
- SA-079: --config 設定檔旗標，載入自訂設定
- SA-082: 背景工作階段指令（agents/attach/logs/stop/rm/respawn）--bg
- SA-083: plugin 子命令群組（install/list/enable/disable/uninstall）
- SA-084: auth 子命令族（--email/--sso/--console/--json/--text）
- SA-085: doctor 子命令，輸出安裝健康診斷報告
- SA-086: mcp add/add-json 子命令，新增 MCP 伺服器
- SA-087: auto-mode 子命令群組（config/defaults/critique/reset）
- SA-088: import 子命令（codex/gemini/cursor，--dry-run，-y/--yes）
- SA-089: ommd purge [path] 子命令
- SA-090: setup-token 子命令，長效認證 token
- SA-091: --forward-subagent-text 旗標（stream-json）
- SA-092: update/upgrade 子命令
- SA-201: 大段貼上折疊（paste collapsing；>800 字元或 >3 行）
- SA-211: --project <PROJECT> 選項，隔離 auto-memory 專案目錄
- SA-039: forward subagent text
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-202: agent loop 對齊（與 Claude Code 行為一致）
- SA-203: plan mode 完整語意（EnterPlanMode/ExitPlanMode/plan 檔/審批切換）
- SA-210: 互動佈局對齊（底部輸入列、助手回應、分隔線、狀態列）

### 含前版任務
- SA-011: --config layers 設定檔層級

## v0.7.0-rc.2（2026-12-18，BATCH-20261218-0402，部署 b377d3599）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-058: --no-chrome 選項，隱藏瀏覽器 Chrome 桌面整合
- SA-060: ultrareview 功能，提供程式碼審查回饋
- SA-065: claude doctor 子命令，診斷 Claude Code 安裝狀態、設定檔、API 連線
- SA-066: claude mcp 子命令群組，完整 MCP 伺服器生命週期管理
- SA-073: --max-tokens 旗標，控制模型輸出上限
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載（重試、SHA256 驗證）
- SA-079: --config 設定檔旗標，載入自訂設定
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-082: 背景工作階段指令（agents/attach/logs/stop/rm/respawn）--bg
- SA-083: plugin 子命令群組（install/list/enable/disable/uninstall）
- SA-084: auth 子命令族（--email/--sso/--console/--json/--text）
- SA-085: doctor 子命令，輸出安裝健康診斷報告
- SA-086: mcp add/add-json 子命令，新增 MCP 伺服器
- SA-087: auto-mode 子命令群組（config/defaults/critique/reset）
- SA-088: import 子命令（codex/gemini/cursor，--dry-run，-y/--yes）
- SA-089: ommd purge [path] 子命令
- SA-090: setup-token 子命令，長效認證 token
- SA-091: --forward-subagent-text 旗標（stream-json）
- SA-092: update/upgrade 子命令
- SA-093: Sandbox 子命令與 sandbox 讀取限制規則
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-201: 大段貼上折疊（paste collapsing；>800 字元或 >3 行）
- SA-211: --project <PROJECT> 選項，隔離 auto-memory 專案目錄
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-214: 會話暫存目錄（scratchpad directory）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: 工具使用政策，引導模型優先使用專用工具
- SA-217: agent-prompt 子命令，向特定代理發送提示詞
- SA-220: ommd session 子命令
- SA-221: ommd 登入功能（auth login/logout/status）
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換（保險絲標記為密碼分析）
- SA-250: 子代理 system prompt，明確標示子代理身份
- SA-255: 啟動畫面歡迎框對齊 Claude Code
- SA-258: 裝置管理登入（managed setting）

### 未通過驗收，待重做
- D-004: instance 測試操作真實 herdr（建 swe-999 tab、對 lead 打 moda/esc）
- D-020: 互動模式非法 UTF-8 輸入直接終止 session（修復中）
- D-022: session 接續雙缺陷：-c 永遠選不到具名 session、--name 具名 session 全部共用佔位 UUID（修復中）

### 含前版任務
- SA-011: --config layers 設定檔層級
- SA-039: forward subagent text
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-202: agent loop 對齊（與 Claude Code 行為一致）
- SA-203: plan mode 完整語意（EnterPlanMode/ExitPlanMode/plan 檔/審批切換）
- SA-210: 互動佈局對齊（底部輸入列、助手回應、分隔線、狀態列）

## v0.7.0-rc.1（2026-12-18，BATCH-20261218-0401，部署 c28b13524）
- SA-048: 遠端控制前置字元，支援遠端控制伺服器連線
- SA-058: --no-chrome 選項，隱藏瀏覽器 Chrome 桌面整合
- SA-060: ultrareview 功能，提供程式碼審查回饋
- SA-065: claude doctor 子命令，診斷 Claude Code 安裝狀態、設定檔、API 連線
- SA-066: claude mcp 子命令群組，完整 MCP 伺服器生命週期管理
- SA-073: --max-tokens 旗標，控制模型輸出上限
- SA-074: --run 旗標進入持續互動模式
- SA-076: --json-schema JSON Schema 驗證旗標
- SA-078: --startup-download 啟動檔案下載（重試、SHA256 驗證）
- SA-079: --config 設定檔旗標，載入自訂設定
- SA-081: --fork-session 分叉會話，修復 --resume 不分叉與歷史未持久化
- SA-082: 背景工作階段指令（agents/attach/logs/stop/rm/respawn）--bg
- SA-083: plugin 子命令群組（install/list/enable/disable/uninstall）
- SA-084: auth 子命令族（--email/--sso/--console/--json/--text）
- SA-085: doctor 子命令，輸出安裝健康診斷報告
- SA-086: mcp add/add-json 子命令，新增 MCP 伺服器
- SA-087: auto-mode 子命令群組（config/defaults/critique/reset）
- SA-088: import 子命令（codex/gemini/cursor，--dry-run，-y/--yes）
- SA-089: ommd purge [path] 子命令
- SA-090: setup-token 子命令，長效認證 token
- SA-091: --forward-subagent-text 旗標（stream-json）
- SA-092: update/upgrade 子命令
- SA-093: Sandbox 子命令與 sandbox 讀取限制規則
- SA-172: blockReads/blockWritesOutsideWorkingDirectories 工作目錄圍欄
- SA-173: disableBypassPermissionsMode/disableAutoMode managed 政策閘門
- SA-175: availableModels/availableModelsMatch/deniedModels 模型閘門
- SA-180: auto mode 權限分類器不限 Claude 模型
- SA-197: session scratchpad 目錄，每 session 專屬暫存目錄
- SA-201: 大段貼上折疊（paste collapsing；>800 字元或 >3 行）
- SA-211: --project <PROJECT> 選項，隔離 auto-memory 專案目錄
- SA-213: worktree 存取隔離工具（EnterWorktree/ExitWorktree）
- SA-214: 會話暫存目錄（scratchpad directory）
- SA-215: --agents-file 選項，載入代理檔案
- SA-216: 工具使用政策，引導模型優先使用專用工具
- SA-217: agent-prompt 子命令，向特定代理發送提示詞
- SA-220: ommd session 子命令
- SA-221: ommd 登入功能（auth login/logout/status）
- SA-238: system prompt 環境資訊注入
- SA-242: 工具使用政策，優先使用專用工具而非 bash
- SA-245: 自動模型切換（保險絲標記為密碼分析）
- SA-250: 子代理 system prompt，明確標示子代理身份
- SA-255: 啟動畫面歡迎框對齊 Claude Code
- SA-258: 裝置管理登入（managed setting）

### 未通過驗收，待重做
- D-004: instance 測試操作真實 herdr（建 swe-999 tab、對 lead 打 moda/esc）
- D-020: 互動模式非法 UTF-8 輸入直接終止 session（修復中）
- D-022: session 接續雙缺陷：-c 永遠選不到具名 session、--name 具名 session 全部共用佔位 UUID（修復中）

### 含前版任務
- SA-011: --config layers 設定檔層級
- SA-039: forward subagent text
- SA-049: replay user messages
- SA-053: teleport 功能
- SA-202: agent loop 對齊（與 Claude Code 行為一致）
- SA-203: plan mode 完整語意（EnterPlanMode/ExitPlanMode/plan 檔/審批切換）
- SA-210: 互動佈局對齊（底部輸入列、助手回應、分隔線、狀態列）

## v0.6.0（2026-12-16，BATCH-20261215-0032，部署 78bf1e5c）
- D-019: 互動模式 Agentic loop 上限改為可設定（--max-turns），預設 1000，耗盡時優雅結束而非直接終止
- SA-206: 新增 --list-models 選項，列出當前端點提供的所有可用模型 ID
- SA-212: 新增 --remote-control-client <ADDR> 選項，允許連接遠端控制伺服器進行遠端控制和協作
- SA-248: 新增 Core system prompt（身分與語氣、回應長度與格式、主動性界限）

## v0.6.0-rc.3（2026-12-15，BATCH-20261215-0032，部署 78bf1e5c）
- D-019: 互動模式 Agentic loop 上限改為可設定（--max-turns），預設 1000，耗盡時優雅結束而非直接終止
- SA-206: 新增 --list-models 選項，列出當前端點提供的所有可用模型 ID
- SA-212: 新增 --remote-control-client <ADDR> 選項，允許連接遠端控制伺服器進行遠端控制和協作
- SA-248: 新增 Core system prompt（身分與語氣、回應長度與格式、主動性界限）

### 含前版任務
- SA-011: 新增 --settings 與 --setting-sources 選項，允許載入自訂設定檔或指定設定來源
- SA-016: --debug/--debug-file 命令列除錯選項
- SA-200: 互動模式工具呼叫與結果呈現（tool call／result rendering）
- SA-210: 互動模式啟動歡迎畫面與佈局視覺呈現對齊 Claude Code

## v0.6.0-rc.2（2026-12-15，BATCH-20261215-0031，部署 0615ce64）
- D-019: 互動模式 Agentic loop 上限改為可設定（--max-turns），預設 1000，耗盡時優雅結束而非直接終止
- SA-206: 新增 --list-models 選項，列出當前端點提供的所有可用模型 ID
- SA-212: 新增 --remote-control-client <ADDR> 選項，允許連接遠端控制伺服器進行遠端控制和協作
- SA-248: 新增 Core system prompt（身分與語氣、回應長度與格式、主動性界限）

### 含前版任務
- SA-011: 新增 --settings 與 --setting-sources 選項，允許載入自訂設定檔或指定設定來源
- SA-016: --debug/--debug-file 命令列除錯選項
- SA-200: 互動模式工具呼叫與結果呈現（tool call／result rendering）
- SA-210: 互動模式啟動歡迎畫面與佈局視覺呈現對齊 Claude Code

## v0.6.0-rc.1（2026-12-13，BATCH-20261213-2335，部署 95ff870c）
- D-019: 互動模式 Agentic loop 上限改為可設定（--max-turns），預設 1000，耗盡時優雅結束而非直接終止
- SA-206: 新增 --list-models 選項，列出當前端點提供的所有可用模型 ID
- SA-212: 新增 --remote-control-client <ADDR> 選項，允許連接遠端控制伺服器進行遠端控制和協作
- SA-248: 新增 Core system prompt（身分與語氣、回應長度與格式、主動性界限）

### 含前版任務
- SA-016: --debug/--debug-file 命令列除錯選項
- SA-200: 互動模式工具呼叫與結果呈現（tool call／result rendering）
- SA-210: 互動模式啟動歡迎畫面與佈局視覺呈現對齊 Claude Code

## v0.5.0-rc.3（2026-12-12，BATCH-20261212-1706，部署 2cd2ab35）

### 未通過驗收，待重做
- SA-200: 無使用者可見變化（驗收環境問題：模型端點 127.0.0.1:4000 回 HTTP 400，沙盒未帶 proxy 憑證，未發生任何工具呼叫，與 REQ-200 渲染實作無關；待 qa 在憑證設定正確的沙盒重新驗收，延到下一版）。

### 含前版任務
- SA-016: 恢復合併時意外刪除的 551 行程式碼（工具呈現、權限通知等內容）
- SA-062: 背景工作階段指令（agents／attach／logs／stop／rm／respawn）；修正 session-not-found 錯誤格式與 welcome 畫面輸出
- SA-063: 新增 plugin 子指令支援，包括 install、list、enable、disable 等插件管理功能
- SA-207: 雲端功能（Cloud；REQ-205）：遠端開發功能允許用戶在遠端機器或容器中執行 ommd，同時在本地機器上使用熟悉的編輯器和工具進行開發。
- SA-210: 互動模式啟動畫面加入歡迎訊息，assistant 標記恢復 Claude Code 的空行與顏色（REQ-207）。

## v0.5.0-rc.2（2026-12-12，BATCH-20261212-0733，部署 152f6f3a）

### 未通過驗收，待重做
- SA-200: 互動模式工具呼叫與結果呈現（REQ-200；D-023 規格化）；PM 2026-12-12 重驗判定 FAIL，條件 #1（AC-200-01）未通過：模型端點 127.0.0.1:4000 回 HTTP 400，未發生任何工具呼叫，無法驗證摘要是否正確僅截斷第一行，見 docs/acceptance/SA-200.md；非本版功能，待重做後於後續版本重新驗收。

## v0.4.0（2026-12-09，BATCH-20261209-2151，部署 d74673744e54f77fccd2ce5172900f72df7a63f3）
- SA-200: 互動模式工具呼叫與結果呈現（tool call／result rendering；REQ-200；GitHub issue wusung/oh-my-moda#4；D-023 規格化）：工具呼叫單行標頭 `● <工具名>(<摘要>)`（指令首行、≤80 字元截斷）；⎿ 結果摘要（前 3 行＋`… +N lines`；is_error 前 5 行）；模型說明文字照 REQ-154 顯示、與工具渲染時間序交錯；spinner＋經過時間（非 TTY 不印）；auto/accept/dontAsk 自動放行不印逐條權限行；本 REQ 新增/更動字串全英文；`-p` 輸出不受影響。
  註：SA-200 未經本版（v0.4.0-rc.1）驗收；最近一次驗收為 2026-12-07 判定 FAIL（Redo），待重做後於後續版本重新驗收。

## v0.3.0（2026-12-09，BATCH-20261209-0402，部署 dd5f8833，tag v0.3.0）
- SA-206: `--list-models` 驗收通過（功能自 v0.1.4 起已存在）；新增 `--vscode-insiders` 旗標，啟用內建 VS Code Insiders 編輯器模式。

## v0.2.0（2026-12-09，cut/v0.2.0＋cherry-pick，部署 63125722，tag v0.2.0）
- SA-001: 內建工具：提供 Read、Write、Edit、Bash、Glob、Grep、WebFetch 等基本能力，使 AI 能操作檔案系統、執行指令、搜尋內容和網路資源。
- SA-011: 新增 `--settings` 與 `--setting-sources` 選項，允許載入自訂設定檔或指定設定來源。
- SA-018: 詳細輸出：--verbose 選項提供更多運行資訊和診斷細節，用於 troubleshooting。
- SA-061: `--fork-session` 旗標搭配 `--resume` 或 `--continue` 使用時，在恢復工作階段（session）的同時建立一個新的 session ID，而不沿用原會話的 ID。原會話維持不變，新會話完整繼承原會話的對話歷史，之後兩個會話各自獨立演進。等同於「從當前對話分叉出一條新分支」。
- SA-205: 裝置碼流程驗證（Device Code Flow；REQ-101）：在無瀏覽器或輸入受限環境中提供驗證機制，使得 ommd 能夠在伺服器、容器或其他受限終端機上完成身份驗證流程。
  REQ：oh-my-moda/docs/requirements/sa/REQ-101-device-code-flow.md（SA 2026-12-06）
- SA-207: 雲端功能（Cloud；REQ-205）：遠端開發功能允許用戶在遠端機器或容器中執行 ommd，同時在本地機器上使用熟悉的編輯器和工具進行開發。
  REQ：oh-my-moda/docs/requirements/sa/REQ-205-remote-development.md（SA 2026-12-06）
- SA-212: 遠端控制客戶端（remote control；REQ-208）：--remote-control-client <ADDR> 選項允許用戶連接到一個遠端控制伺服器，以便遠端控制和協作。
  REQ：oh-my-moda/docs/requirements/sa/REQ-208-remote-control-client.md（SA 2026-12-06）

## v0.1.4（2026-12-07，BATCH-20261207-1140，部署 4026124）
- D-005: 修正互動工具調用渲染，啟用基於 TTY 狀態的事件渲染並添加延遲防止閃爍
- D-023: 改進互動工具渲染，啟用 render_tool_events 基於 TTY 狀態並加入 spinner 延遲防止閃爍
- SA-011: Config layers
- SA-049: 新增 --replay-user-messages 旗標，允許重播用戶訊息
- SA-053: 新增 `--teleport` 旗標
- SA-063: 新增 plugin 子指令支援，包括 install、list、enable、disable 等插件管理功能
- SA-153: 添加 permission gate 拒絕優先級檢查
- SA-202: 新增 `/forward-subagent <agent_id> <message>` 指令
- SA-203: 修復 plan mode 無進度偵測邏輯，確保 agent.run() 在無顯式來源時生成預設系統提示
- SA-204: 內建工具預設停用（--tools 語意），更新 CLI 和 main 以支援 --tools 標誌

## v0.1.4-rc.3（2026-12-07，BATCH-20261207-2032，部署 4026124）
- SA-063: 新增 plugin 子指令支援，包括 install、list、enable、disable 等插件管理功能
- SA-053: 新增 `--teleport` 旗標
- SA-049: 新增 --replay-user-messages 旗標，允許重播用戶訊息
- SA-011: Config layers
- SA-153: 添加 permission gate 拒絕優先級檢查
- SA-202: 新增 `/forward-subagent <agent_id> <message>` 指令
- SA-203: 修復 plan mode 無進度偵測邏輯，確保 agent.run() 在無顯式來源時生成預設系統提示
- SA-204: 內建工具預設停用（--tools 語意），更新 CLI 和 main 以支援 --tools 標誌
- D-023: 改進互動工具渲染，啟用 render_tool_events 基於 TTY 狀態並加入 spinner 延遲防止閃爍
- D-005: 修正互動工具調用渲染，啟用基於 TTY 狀態的事件渲染並添加延遲防止閃爍
## v0.1.4-rc.1（2026-12-07，BATCH-20261207-0433，部署 db60b63）
- SA-049: 新增 --replay-user-messages 旗標，允許重播用戶訊息
- SA-204: 內建工具預設停用，新增 --tools 旗標來控制工具載入
- D-023: 改進互動工具渲染，啟用 render_tool_events 基於 TTY 狀態並加入 spinner 延遲防止閃爍
- SA-039: 修正 forward-subagent 以確實執行子代理並轉發輸出當指定時
- SA-061: 修復 --fork-session 在所有會話解析路徑中的運作，並使 atomic_write 成為公共 API
- SA-063: 新增 plugin 子指令支援，包括 install、list、enable、disable 等插件管理功能
- D-005: 修正互動工具調用渲染，啟用基於 TTY 狀態的事件渲染並添加延遲防止閃爍
- SA-016: 恢復合併時意外刪除的 551 行程式碼（工具呈現、權限通知等內容）

## v0.1.3（2026-12-07，coordinator 收斂，部署 6444bde，tag v0.1.3）
- SA-013: 新增 `--allowed-tools`／`--disallowed-tools`，可指定允許或禁止的工具。
- SA-018: 新增 `--verbose`，輸出較詳細的執行資訊。
- SA-039: `forward-subagent` 子命令會實際執行 subagent 並轉送其輸出。
- SA-049: `--replay-user-messages` 不再與 stdin 讀取互搶輸入。
- SA-053: 新增 `--teleport` 旗標。
- SA-200: 互動模式以單行標頭（`● Bash(ls -l)`）與結果摘要（`⎿ …`）呈現工具呼叫；同一次權限只詢問一次；移除殘留的 DEBUG 輸出。
- SA-203: plan mode 完整語意。
- SA-210: 互動模式啟動畫面加入歡迎訊息，assistant 標記恢復 Claude Code 的空行與顏色（REQ-207）。
- DEVELOP-REGRESS-37237a7: 內部修正——補回 SA-016 合併時遺失的 551 行（工具呈現、權限通知）；重複動作偵測（no-progress）每次工具呼叫只計一次；`NO_COLOR` 只關閉顏色。
- 已知問題：未指定 `--model` 時預設送出 `model=moda`，moda 端點回 HTTP 400；請以 `--model <模型>` 啟動。
- 未收錄（退回重做）：SA-011、SA-016、SA-061、SA-062、SA-204——實作寫在未編譯的 `oh-my-moda/main.rs`，實際未生效。

## v0.1.2（2026-12-06，BATCH-20261206-1301，部署 35de844）
- SA-001: Spinner now respects NO_COLOR and properly erases line with ESC[2K.
- SA-008: Fixed agent test counting of system prompt when no agent type specified.
## v0.1.1（2026-12-06，BATCH-20261206-1248，部署 34f2efa）
- SA-010: 無（因維持為 Redo 狀態，未實際變更功能）
- SEMVER-coordinator: ommd --version 現在會顯示 OMMD_VERSION 環境變數值（若設定），否則退回 crate 版本；這允許透過 v* tag 進行精確版本控管
## 2026-12-06 BATCH-20261206-1106（部署 35ad488）
- D-023: 互動模式下現在會顯示工具調用標頭（如 `● Bash(ls -l)`）和結果摘要（如 `⎿ file.txt`），減少重複權限通知，改善使用者體驗
- SA-200: 互動模式工具呼叫與結果呈現：顯示工具調用單行標頭（如 `● Bash(ls -l)`）和結果摘要（如 `⎿ file.txt`），不印逐次權限通知
- INTEGRATE-a41b55d: 內部修復：解決 changelog 與 backlog 合併衝突，無使用者可見變化
## 2026-12-06 BATCH-20261206-0950（部署 3d574d3）
- 內部修復：修復編輯工具註冊，使編輯工具在 agent 迴路中可用，解決 boot2_tool_loop 測試失敗。

## 2026-12-06 BATCH-20261206-0451（部署 5528477）
- SA-204: 內建工具預設停用（僅 bash 可用），新增 --tools 旗標以啟用其他內建工具，與 Claude Code 語意一致。
## 2026-12-05 BATCH-20261205-2316（未部署：INTEGRATE FAIL，main 合入衝突，交 lead 處理）
- SA-184: ommd 設定環境變數改為 `OMMD_*` 前綴（`OMD_*`／`ANTHROPIC_*` 後備仍可用並一次性警告）；本批次已合入 develop 但**未部署**——main 合入 develop 快照時 `docs/changelog.md`、`oh-my-moda/docs/requirements/backlog.md` 衝突，待 lead 派工修正後重跑整合。部署前使用者無法使用新變數。

## 2026-12-05 BATCH-20261205-2238（無新部署：INTEGRATE SKIP，develop 無新程式碼）
- BOOT-4: 無使用者可見變化（no-op 四驗；已於 BATCH-20261205-2156 出貨）。
- SA-184: 未通過驗收（`sa184_ommd_naming` 別名解析測試失敗），未合入、未部署；修正後再議。

## 2026-12-05 BATCH-20261205-2233（無新部署：INTEGRATE SKIP，develop 無新程式碼）
- BOOT-4: 無使用者可見變化（重複合併單 no-op 三驗；已於 BATCH-20261205-2156 出貨，BATCH-20261205-2223 複驗）。

## 2026-12-05 BATCH-20261205-2223（部署 8a95f74）
- D-018: 互動模式逐鍵回顯修復（issue #1）——移除 session 級 ECHO 關閉，改由核心行規程逐鍵回顯；退格可即時修改；預打輸入不會重複印出；`--print`／非 TTY 路徑行為不變。
- BOOT-4: 無使用者可見變化（已於 BATCH-20261205-2156 出貨；本輪為 no-op 重驗）。

## 2026-12-05 BATCH-20261205-2156（部署 b698873）
- SA-174：新增 `fallbackModel` 備援模型鏈——模型請求遇 HTTP 5xx 時依序切換備援模型（去重、上限 3 個、`default` 展開為當前 model.name、managed settings 整體取代 file 層、鏈上條目同樣受 availableModels／deniedModels 政策過濾）；同一輪（turn）內黏著、下一輪回主模型；切換通知走 stderr 單行（`notice: model-fallback from=<a> to=<b> reason=http_<status>`），不污染 stdout；鏈全滅時錯誤訊息列出各模型與狀態碼。僅 5xx 觸發，401／403／429／連線失敗不觸發。可用 `--fallback-model a,b,c`（僅本次 session）或 settings `fallbackModel` 設定。
- BOOT-4：ommd 自舉驗證——已部署的 ommd 自行執行一張 swe 交接單（移除 fs.rs 未使用 import，commit `4d25ed6`），產出可合入的 commit；無使用者可見變化。

## 2026-12-05 BATCH-20261205-2123（部署 037e1d4）
- D-016: agent 記憶目錄改為依 git 儲存庫根目錄派生（`~/.claude/projects/<repo-key>/memory`），不再所有專案共用同一記憶目錄；linked worktree 與主 repo 共享同一份記憶；未在 git 目錄下執行時以 cwd 為準；`OMD_MEMORY_DIR` 仍可覆寫。既有固定路徑下的記憶檔不自動搬移。

## 2026-12-05 BATCH-20261205-2103（部署 c8b6c3d）
- D-015: bash 工具的命令逾時現在真正生效（先前 30 秒上限形同虛設，逾時不會終止命令）；可用環境變數 `OMD_BASH_TIMEOUT_SECS` 覆寫逾時秒數（預設仍為 30 秒）。
- SA-175: 模型選擇治理——可設定 `availableModels`／`deniedModels`／`availableModelsMatch`／`enforceAvailableModels`；不合規模型在啟動時被拒絕（或依清單改道）、`/model` 清單自動過濾、subagent 模型參數同樣受政策閘控；未設定時行為完全不變。

- SA-046: `ommd` agent 結束時自動將當輪對話中的關鍵決策（`"summary": "..."` 欄位）寫入 project memory（`memory/<slug>.md`，frontmatter `type: project`）並更新 `MEMORY.md` 索引；同名記憶更新而不重複；無 summary 時不寫入；失敗不影響 agent run；可用 `OMD_MEMORY_DIR` 覆寫目標目錄（測試用）。
- SA-045: 新增 `--plugin-url <url>` 選項，從 HTTP(S) URL 下載 plugin .zip 並於本次 session 載入；下載一次後即走 SA-044 的 zip 載入路徑（skill bundle → SkillManager session registry，`/skill <name>` 可用）；僅接受 http/https、30 秒逾時、50 MiB 上限；無效 URL／非 2xx 狀態／非 zip 內容皆以 exit 1 與明確錯誤訊息結束；zip-slip 防護與暫存目錄清理由既有機制繼承。
- SA-044: 新增 `--plugin-dir <path>` 選項，支援從目錄或 .zip 載入 plugin（skill bundle：目錄內含 `SKILL.md`）；載入的 plugin 註冊至 session registry 並可立即透過 `/skill <name>` 使用；無效路徑以 exit 1 與明確錯誤訊息結束；zip 解壓含 zip-slip 防護、解壓目錄隨 agent 生命週期自動清理。
- SA-006: 新增 `ommd agent prompt` 指令，支援 `--label` 選項過濾 agent 名稱（模糊比對），並預設輸出 JSON 格式。
- SA-006（重作）：依 REQ-006-subagents.md 實作 `--agent`／`--agents`（JSON 字串或檔案、單物件或陣列、同名覆蓋內建）、背景代理建立（UUID、isolation none/worktree/remote）、訊息傳遞與查詢（send_message／get_subagent）、生命週期管理（create/list/get/terminate，terminate 改為標記 Terminated）；註冊 create_subagent／list_subagents／get_subagent／terminate_subagent 四個工具於 Agent 初始化。取代 321c239 的錯誤實作（該 commit 的 `agent-prompt` 指令保留，不受影響）。
