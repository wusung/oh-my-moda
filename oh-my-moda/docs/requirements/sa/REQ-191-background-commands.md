# 功能說明

Claude Code 的 Bash 工具支援 `run_in_background: true`：指令作為**背景任務**啟動，Claude 繼續其他工作；以 `/tasks` 列出與停止；背景任務不阻塞回合。本 REQ 涵蓋背景指令的生命週期、時限與資源上限。

【來源: https://code.claude.com/docs/en/tools-reference（2026-12-05 讀取，Background commands／Time limit／Raise the time limit／Foreground commands that move to the background／Memory limit on Linux and WSL 諸節）】

CC 行為要點：

- **啟動**：`run_in_background: true` → 背景任務；`/tasks` 可列出與停止；停止後 Claude 繼續往下（不再等待）。
- **歸屬與結束**：foreground subagent 啟動的背景指令，隨該 subagent 結束（完成／失敗／中斷）而停止；主對話或 background subagent 啟動的指令，在最終回應之後仍繼續，直到自行結束、被停止或達時限。`-p` 模式下，主對話啟動的背景指令可在結果之後繼續等待；但 `-p` 結束時，background subagent 啟動的指令會被停止。
- **時限**（限無人值守情境：`-p`、Agent SDK、CI、cloud session；本機互動終端無時限）：背景啟動的指令 30 分鐘，或以 `run_in_background` 附帶的 `timeout`（上限 2 小時）；前景指令因逾時移入背景者，自移入起再給 30 分鐘。prompt 以純文字傳入的 `-p` 執行，兩者預設改為 10 分鐘。需 CC v2.1.285+（v2.1.288 前適用於所有 session）。
- **調整上限**：`BASH_DEFAULT_TIMEOUT_MS`（>1,800,000 取代 30 分鐘預設；純文字 `-p` 中 >600,000 取代 10 分鐘預設）、`BASH_MAX_TIMEOUT_MS`（>7,200,000 將 2 小時上限上調；`BASH_DEFAULT_TIMEOUT_MS` 超過上限亦同步推高上限）。單位毫秒；只能調高、不能調低。
- **到期處置**：到期即停止並告知 Claude 原因；Claude 可帶較長 `timeout` 重新啟動。
- **前景自動移入背景**：前景指令逾時未完成 → 自動移入背景（指令以 `sleep` 開頭者除外）。`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` 或 bare mode 停用此自動行為（逾時即停止）。
- **移入背景的回報**：`Command did not complete within its <N>s timeout and was moved to the background`（<N> 為實際生效的 timeout），接任務 ID 與輸出寫入的檔案路徑；互動 session 中 background subagent 的指令可於 3 分鐘（180 秒）後移入（早於逾時）；`cd`／`pushd`／`popd`／`chdir` 在背景化後不生效，回報 `Session cwd remains <dir>; …`。
- **記憶體上限（Linux/WSL）**：`CLAUDE_CODE_TOOL_MEMORY_LIMIT`（bytes 或 K/M/G/T 後綴；`0`/`off`/`false`/`no`/`none` 關閉；其他無法解析的值忽略）以 cgroup 限制 Bash／PowerShell／Monitor 指令的記憶體；**全 session 所有此類指令共用同一上限**（非每指令各自計算）；cgroup 建立失敗 → 不限制且 debug log 說明原因；設定在行程啟動後首次生效即固定，之後變更需重啟；核心因超限殺掉行程時，結果不會標明是上限所致。需 CC v2.1.233+。
- `CLAUDE_CODE_TOOL_MEMORY_CGROUP_EXCLUDE`：逗號分隔的種類排除清單——`mcp`、`lsp`、`hooks`、`plugin`、`helper`、`agent`；`none`＝全部納入上限；`all-new`＝只限 Bash／PowerShell／Monitor；未知名稱忽略；未設定時由伺服器下發的預設集合決定（可能隨時間變動）。**權限閘門 hook 及其呼叫的 MCP server 永遠排除在上限外**。需 CC v2.1.246+。

omd 現況：Bash 工具僅有前景逾時（`bash_timeout_secs()`，env 可調上限）；**無 `run_in_background`、無背景任務註冊表、無 `/tasks` 背景項、無時限分級（30 分／2 小時／`-p` 10 分）、無 `BASH_DEFAULT_TIMEOUT_MS`／`BASH_MAX_TIMEOUT_MS`、無自動移入背景、無 `CLAUDE_CODE_TOOL_MEMORY_LIMIT`／cgroup 記憶體上限**。REQ-158（agent teams）僅禁止 in-process teammate 背景化 subagent；REQ-036 為 `--background` daemon 模式，語義不同。

# 使用者故事

作為 ommd 使用者，我希望長時間指令（dev server、watch build、輪詢 CI）能丟到背景執行、繼續對話、隨時在 `/tasks` 看到並停止它；無人值守的 `-p` 執行不會讓背景指令無限掛著；失控的建置不會吃光記憶體拖垮整個 session。

# 功能需求 (FR)

- FR-191-01（`run_in_background`）：Bash 工具新增 `run_in_background: bool`（預設 false）；`true` → 指令立即背景化，工具立即回傳 `{task_id, output_file}`；Claude 可繼續對話。
- FR-191-02（背景任務註冊表）：session 內維護背景任務表（task_id、command、started_at、狀態 running/stopped/exited、exit code、輸出檔路徑）；`/tasks`（REQ-112）列出並可 `x` 停止；停止語義＝終止 process group。
- FR-191-03（歸屬與生命週期）：foreground subagent 的背景指令隨該 subagent 任一結束方式（完成／失敗／中斷）而停止；主對話／background subagent 啟動者，於回合結束後續跑；`-p` 結束時停止 background subagent 啟動的指令；主對話啟動者在 `-p` 下可續等（對齊 CC）。
- FR-191-04（時限）：無人值守 session（`-p`、CI、SDK）：背景指令預設 30 分鐘；可用 `run_in_background` 附帶的 `timeout` 覆蓋（上限 2 小時）；前景移入背景者自移入起 30 分鐘；純文字 prompt 的 `-p` 預設 10 分鐘。互動終端 session：不設時限。
- FR-191-05（環境變數）：`BASH_DEFAULT_TIMEOUT_MS`（>1,800,000 覆蓋 30 分預設；純文字 `-p` 中 >600,000 覆蓋 10 分預設）、`BASH_MAX_TIMEOUT_MS`（>7,200,000 上調 2 小時上限）；單位毫秒；只能調高；設成超過上限的值會連動放寬上限。
- FR-191-06（到期處置）：到期 → 停止指令並向模型注入一則系統訊息 `Background command "<description>" was stopped after reaching its background time limit`；模型可帶更長 `timeout` 重啟。
- FR-191-07（前景逾時自動移背景）：前景指令逾時未完成 → 移入背景而非停止（指令以 `sleep` 開頭除外）；`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` 或 bare/`--bare` 模式 → 逾時直接停止。移入時回報明確訊息（含實際 timeout 秒數、task id、輸出檔路徑）。
- FR-191-08（cwd 不延續）：移入背景之指令內的 `cd`／`pushd`／`popd`／`chdir` 不影響 session cwd；結果訊息附 `Session cwd remains <dir>; directory changes made by the backgrounded command do not apply to subsequent commands.`。
- FR-191-09（3 分鐘移入，條件式）：互動 session 中 background subagent 的指令可於 180 秒移入背景並回報（見 OQ-3）。
- FR-191-10（記憶體上限）：`CLAUDE_CODE_TOOL_MEMORY_LIMIT`（bytes 或 K/M/G/T 後綴；`0`/`off`/`false`/`no`/`none` 關閉；其餘無法解析值忽略）對 Bash＋Monitor（REQ-190）指令以 cgroup（Linux/WSL）套用 session 級共用上限；cgroup 建立失敗 → 不限制＋debug log；行程首次啟動後設定即固定；核心 OOM kill 不在結果中標示。僅 Linux/WSL；其他平台忽略此變數。
- FR-191-11（排除清單）：`CLAUDE_CODE_TOOL_MEMORY_CGROUP_EXCLUDE`：逗號分隔種類（`mcp`/`lsp`/`hooks`/`plugin`/`helper`/`agent`）；`none`＝全納入；`all-new`＝僅 Bash/Monitor；未知名稱忽略；未設定時採內建預設集合；權限閘門 hook 及其 MCP server 永遠排除。
- FR-191-12（輸出落檔）：背景指令 stdout/stderr 寫入 session 暫存檔（路徑隨啟動結果回傳），供 `/tasks` 檢視與除錯；session 結束清理（或依 `CLAUDE_CODE_SESSION_RETENTION`，見 REQ-176）。
- FR-191-13（背景命令完成通知）：背景指令結束（Exited／Stopped）時，模型在下一次請求（回合進行中即為同一回合的下一個請求；互動會話閒置時自成一回合）收到一則 `<task-notification>` 通知；每則含 `<task-id>`、`<output-file>`、`<status>`（completed／failed／killed）與 `<summary>`。`summary` 結尾：Exited 碼 0 → `completed (exit code 0)`；Exited 碼 n → `failed with exit code n`；無結束碼 → `was terminated by a signal`；Stopped → 沿用 `StopReason::message` 現有文字。描述取命令第一行，換行換空白，`<`、`>`、`&` 轉為 `&lt;`、`&gt;`、`&amp;`；不放輸出內容，只給檔案路徑。每個命令只通知一次，並寫入會話紀錄，之後的請求仍看得到。通知送給啟動命令的一方：主對話啟動的送主對話；子代理啟動的送該子代理自己，不出現在主對話。描述中的 `@` 轉為 `&#64;`，避免被當成檔案引用。互動會話閒置時自成一回合的通知，與背景審查同樣執行 `UserPromptSubmit` hook（REQ-309 FR-309-09）；附在既有請求中的通知不執行。使用者主動停止的（User）不喚醒閒置的會話，等下一次請求時一起送。會話切換後（例如 `/clear`）已脫離的項目只在畫面顯示摘要，不送給模型。因離開（Leave）或子代理結束（SubagentEnd）而停止的不通知。`-p` 模式只在回合進行中通知，回答印出後不再多送。

# 非功能需求

- NFR-191-01：背景任務註冊表記憶體佔用上限（如 100 筆）；超出淘汰最舊已結束項。
- NFR-191-02：背景指令不得佔用 session 主迴圈（獨立 task/process group；kill 以 process group 為單位避免孤兒）。
- NFR-191-03：時限計時誤差 ≤ 1 秒；時限觸發與 `/tasks` 手動停止競態時，以先到者為準且結果一致。
- NFR-191-04：`BASH_*` 環境變數解析失敗 → 忽略並 log，不得 panic 或拒絕啟動。
- NFR-191-05：cgroup 設定失敗不得影響指令執行本身（僅失去上限保護）。

# 非目標（本 REQ 不做）

- Monitor 工具（REQ-190）與其事件注入；`/tasks` UI 呈現細節（REQ-112）；Cron 排程（REQ-088）。
- PowerShell 的對應行為（ommd 無 PowerShell 工具；Windows 支援另計）。
- Windows 上的 cgroup 記憶體上限（平台不支援；文件化即可）。
- 互動鍵盤將前景切背景（若 ommd 已有類似機制則沿用）。

# 驗收條件（可測試）

- AC-191-01：`run_in_background: true` 執行 `sleep 5; echo done > /tmp/x` → 工具立即回傳含 task_id；5 秒後輸出檔含 `done`。
- AC-191-02：`/tasks` 顯示該任務；以 `x` 停止 → process group 被終止（`pgrep` 查無）；回合繼續。
- AC-191-03：`-p` 文字 prompt 下 `run_in_background` 啟動 `sleep 700` → 10 分鐘時被停止，模型收到背景時限訊息。
- AC-191-04：互動模式下 `run_in_background` 啟動 `sleep 2000` → 30 分鐘時被停止；`BASH_MAX_TIMEOUT_MS=9000000`（2.5h）時可存活至 2.5h（測試以縮時注入 clock）。
- AC-191-05：`BASH_DEFAULT_TIMEOUT_MS=1000`（低於預設）→ 預設不變（僅能調高）；`BASH_DEFAULT_TIMEOUT_MS=3600000` → 背景時限變 60 分。
- AC-191-06：前景 `sleep 999`（timeout=2s）逾時 → 自動移入背景（不停止），結果含 "moved to the background" 與 task id；`CLAUDE_CODE_DISABLE_BACKGROUND_TASKS=1` 時改為逾時停止。
- AC-191-07：前景 `sleep 999`（以 `sleep` 開頭）逾時 → 停止而非移入背景。
- AC-191-08：移入背景後，指令內 `cd /tmp` → 後續指令 cwd 仍為 session 原目錄；結果訊息含 `Session cwd remains`。
- AC-191-09：Linux/WSL：`CLAUDE_CODE_TOOL_MEMORY_LIMIT=256M`，背景指令配置 512MB → 被核心 kill；失敗時 debug log 載明 cgroup 未生效（模擬注入）。
- AC-191-10：`CLAUDE_CODE_TOOL_MEMORY_CGROUP_EXCLUDE="mcp,hooks"` → MCP server 與權限閘門 hook 不受上限；未知名稱 `bogus` 被忽略不報錯。
- AC-191-11：foreground subagent 啟動背景指令後 subagent 結束 → 指令被停止；主對話啟動者不受影響。
- AC-191-12：背景命令正常結束（exit code 0）→ 下一次請求收到 `<task-notification>`，`status=completed`，`summary` 結尾 `completed (exit code 0)`，並含 output-file 路徑。
- AC-191-13：背景命令失敗（exit code n）→ `status=failed`，`summary` 為 `failed with exit code n`。
- AC-191-14：信號終止（無結束碼）→ `status=failed`，`summary` 為 `was terminated by a signal`。
- AC-191-15：Stopped（被停止）→ `status=killed`，`summary` 為 `StopReason::message`。
- AC-191-16：子代理啟動的背景命令，通知出現在該子代理的請求，不出現在主對話；因 Leave、SubagentEnd 停止的不通知；`-p` 回答印出後才結束的命令不觸發新的請求，結束碼不變。
- AC-191-20：背景命令第一行含 `@secret.txt` → 通知文字為 `&#64;secret.txt`，請求不附上該檔內容。
- AC-191-21：閒置時的通知回合 → `UserPromptSubmit` hook 執行一次。對照：回合進行中附上的通知 → 不執行。
- AC-191-17：同一命令的通知只有一則；之後的回合，請求中仍看得到該則且沒有重複。
- AC-191-18：互動會話閒置時命令結束 → 自動送出一個含通知的請求，畫面有一行摘要；輸入列打到一半的文字保留。使用者主動停止的命令 → 不自動送出請求，下一則訊息的請求才含通知。
- AC-191-19：啟動背景命令後 `/clear`，命令結束 → 畫面有摘要，不送請求；之後的請求不含該通知。

# 開放問題

- OQ-1【Lead】：背景任務的輸出檔位置與 session 清理策略（沿用 `CLAUDE_CODE_SESSION_RETENTION`／暫存目錄慣例？）。
- OQ-2【Lead】：cgroup v1 與無 cgroup 環境（部分容器）的降級策略——文件僅說「cgroup 建立失敗則不限制」，ommd 沿用即可？
- OQ-3【Lead】：FR-191-09（背景 subagent 指令 3 分鐘移入）是否納入 v1？建議：納入但可由旗標關閉，與 CC 一致。
- OQ-4【PM】：`-p` 純文字 prompt 的 10 分鐘預設是否對 ommd 直接適用（ommd 的 `-p` 語義是否與 CC 一致，REQ-012／REQ-021）？
- OQ-5【Lead】：已由 D-337 取代。背景任務完成時主動注入 `<task-notification>` 通知模型，對齊 Claude Code「下次互動時可見」並擴展為互動閒置時自成一回合；不再僅 `/tasks` 可查（見 FR-191-13、AC-191-12～19）。

# 相依

- REQ-001、REQ-001-bash 相關（bash 工具）、REQ-112（/tasks）、REQ-176（session retention）、REQ-190（Monitor 共用記憶體上限語意）、REQ-158（subagent 背景歸屬）、REQ-012／REQ-021（-p 語義）。
- 程式碼：`crates/oh-my-moda-agent/src/tool/bash.rs`（`run_in_background`）、背景任務註冊表（新模組）、`crates/oh-my-moda-cli`（`/tasks` 整合、env 解析）、Linux cgroup 封裝（新）。

# 建議里程碑

待 PM 裁決（建議 M3，與 REQ-190 Monitor 併批——共用背景執行基礎設施）。本 REQ 為規格，不構成實作授權；派工由 Lead 決定。

# 變更紀錄

- 2026-12-05：初版。來源：使用者指示巡檢並挑選未有 REQ 的功能區。CC 行為依 code.claude.com/docs/en/tools-reference（Background commands 節：run_in_background、/tasks、subagent 歸屬、-p 語義、時限 30 分／2 小時／-p 文字 10 分、v2.1.285/v2.1.288、BASH_DEFAULT_TIMEOUT_MS／BASH_MAX_TIMEOUT_MS、前景逾時自動移入背景與 sleep 例外、CLAUDE_CODE_DISABLE_BACKGROUND_TASKS、bare mode、cwd 不延續訊息、CLAUDE_CODE_TOOL_MEMORY_LIMIT（v2.1.233+）與 CLAUDE_CODE_TOOL_MEMORY_CGROUP_EXCLUDE（v2.1.246+、種類清單、權限閘門 hook 永遠排除）、2026-12-05 讀取）。ommd 現況：bash.rs 僅前景逾時；無背景任務註冊表；無 cgroup 上限；REQ-036 為 --background daemon（不同語義）；REQ-158 僅涉及 subagent 背景限制。
- 2026-12-31：依 D-337 交接單「lead 補充：範圍、設計與測試」補充 FR-191-13（背景命令完成通知）與 AC-191-12～19，取代 OQ-5「v1 不主動打斷」建議，對齊 Claude Code 完成即通知。
- 2026-12-31：依 D-337 交接單與 `docs/notes/swe/D-337.md`，FR-191-13 改為通知啟動者（含子代理）、跳脫 `@`、閒置通知執行 `UserPromptSubmit`；修訂 AC-191-16，新增 AC-191-20、21。
