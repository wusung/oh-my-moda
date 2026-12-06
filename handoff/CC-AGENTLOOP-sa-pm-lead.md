**Task ID:** CC-AGENTLOOP（對齊 Claude Code 的代理工作迴圈：從探索收斂到動手）
**From:** coordinator → **To:** sa（wD:p18，主責）；pm（wD:pW）、lead（wD:pT）副知
**使用者原話（2026-12-05 23:3x）：**「讓 sa 去讀 claude code 現在的作法，讓 pm/lead 去對齊這個功能」
**起因：** swe-ommd 做 SA-197 時 31 分鐘、68 次工具呼叫**全是 `bash`**（grep／sed -n／cat），0 次 Read／Edit／Write／Grep／Glob，0 個檔案修改（handoff/SA-197-swe-ommd-stall-lead.md）；畫面只見權限通知（issue #4，handoff/OMMD-UX-display-sa-lead.md）。同一任務在 Claude Code（moda）上，swe 會讀檔後直接 Edit、逐步推進。

## SA：讀 Claude Code 現在的作法，寫成差距分析與 REQ
以 Claude Code 官方文件與實際行為（可在 moda tab 觀察）為準，逐項比對 ommd（已部署版 `jq -r .bin ~/.local/state/oh-my-moda/deployed.json`，實測只在 `scripts/boot-sandbox.sh` 沙盒）：
1. **工具組與工具選擇**：Claude Code 提供 Read／Edit／Write／Grep／Glob／Bash／TodoWrite 等，system prompt 要求「有專用工具就不用 bash 的 cat/grep/sed」；ommd 實際給模型哪些工具、description 與 system prompt 怎麼寫、為何模型只用 bash（對照 REQ-001、REQ-016）。
2. **system prompt 的工作指引**：Claude Code 對「探索 → 計畫 → 修改 → 驗證」的指示、簡潔回報、任務追蹤（TodoWrite）；ommd 的 system prompt 內容。
3. **迴圈控制**：迭代／輪數上限（ommd `OMD_MAX_ITERATIONS`，issue #2、D-019）、重複呼叫偵測、context 壓縮（autocompact）對長任務的作用。
4. **session 身分**：`--name`／`-c`／`--resume`／`--session-id` 語意（ommd 具名 session 共用固定 UUID，ISSUE-4，handoff/ISSUE-4-session-resume-defect.md）。
5. **畫面呈現**：工具呼叫標頭＋結果摘要、模型文字、進度（與 issue #4 合併處理即可）。
產出：`oh-my-moda/docs/requirements/sa/REQ-<新號>-agent-loop-parity.md`（每項：CC 行為＋來源、ommd 現況＋實測證據、FR／AC），交 PM。

## PM：登錄並排序
依使用者先前指示「UX 問題優先修」，本項與 issue #4 同屬 ommd 能否實際做 swe 工作的關鍵，排序由 PM 決定；登錄後交 lead。

## Lead：技術對齊
依 REQ 決定實作與拆單（可先處理最小可行：讓模型拿到並優先使用 Read／Edit／Grep 等專用工具＋system prompt 工作指引），派 swe（moda）實作；不要派給 swe-ommd 自己修自己。

**Notes：** 需求／技術細節由 SA／PM／Lead 自行決定，不問使用者；不用通知 coordinator。不要載入任何 skill。

## 補充：coordinator 實測（2026-12-05 23:36～23:40，部署 8a95f74，沙盒 ommd-sandbox/20261205-212732）
- 原始碼 `crates/oh-my-moda-cli/src/main.rs:1580-1587` 註冊 ReadTool／WriteTool／EditTool／BashTool／FsTool／GlobTool／GrepTool／WebFetchTool（backlog SA-001／SA-017 標 Done）。
- `ommd-moda -p "只列出你目前可用的所有工具名稱"` 回：`Agent, bash, create_subagent, edit, get_subagent, list_subagents, multi_tool_parallel, read, terminate_subagent, write`——**沒有 grep、glob、web_fetch、fs**（模型自述，需以送出的 tools 定義核實；可能是註冊分支條件或名稱衝突）。
- 互動模式要求「用 Read 讀、Edit 改、Grep 搜」：50 秒內只呼叫了 `bash pwd`，檔案未改。
- `-p` 明確要求「用 Edit 改 t1.txt，不要用 bash」：檔案確實改成功（beta→gamma），但程序 120 秒未結束被 timeout 終止（未確認用的是 edit 還是 bash）。
- 結論待 SA／lead 核實：工具「有實作」，但互動模式下模型實際拿到的工具組不完整（Grep／Glob 疑未送出），且模型預設偏向 bash。
