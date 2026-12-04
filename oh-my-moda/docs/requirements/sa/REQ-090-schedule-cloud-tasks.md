# 功能說明
`/schedule`（別名 `/routines`）在對話式流程中建立、更新、列出、觸發「雲端排程任務」（scheduled tasks，前稱 routines）：把「prompt＋一或多個 repository＋連接器」打包成設定，於 Anthropic 託管雲端（或企業自託管環境）依排程、API 呼叫或 GitHub 事件自動執行，即使本機關機也會跑。

> 本文件僅涵蓋雲端排程任務（`/schedule`）；session 內輪詢見 REQ-088（`/loop`）；本機持久排程見 Desktop scheduled tasks（另文件）。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/routines（2026-12 擷取；官方標示為 research preview，行為與限制可能變更）：
- 觸發型別：**Schedule**（排程，可設單次時間點）、**API**（對任務專屬端點送 HTTP POST＋bearer token）、**GitHub**（repo 事件如 PR、release）。任一觸發成立即啟動；一個任務可疊加多個觸發器。{: .doc}
- CLI 建立：`/schedule`（對話式）；可直接帶描述：`/schedule daily PR review at 9am`、`/schedule clean up feature flag in one week`；需 claude.ai 帳號登入，否則回「認證/無法連線」類錯誤且不會建立。`/schedule list`、`/schedule update`、`/schedule run` 管理既有任務；詢問執行歷史（如 `/schedule why did my nightly review do nothing this morning?`）可讀 run log（v2.1.227+）。別名 `/routines`。{: .doc}
- Schedule 觸發：網頁端預設檔（hourly/daily/weekly…）；整點執行可能晚數分鐘（建議設 :07 之類）；自訂 cron 於編輯對話選 **Custom** 或 CLI `/schedule update`，**執行頻率不得高於每小時一次**，否則被拒；cron 五欄獨立時區寫 `CRON_TZ=` 前綴或視為 UTC；一次性任務（one-off）以自然語言描述（如 `/schedule tomorrow at 9am, ...`），到點執行後自動關閉並標記 Completed，可重新啟用。{: .doc}
- API 觸發：任務詳情頁取得端點與 token；每次呼叫產生一次 run；token 刪除即撤銷該觸發器。{: .doc}
- GitHub 觸發：可在網頁新增，或 CLI 請 Claude 代加（需 v2.1.225+）；PR 相關事件會以 PR head commit 作為起點（當 PR 的 repo 是任務第一個 repo 時）。{: .doc}
- 執行環境：Anthropic 託管雲端（預設 Default environment：Limited 網路 + 開放套件管理器 allowlist）或組織自託管環境；每個 repo 每次執行重新 clone；Claude 從 default branch 開始（除非 prompt 指定）；產出推到 `claude/` 前綴分支（除非 prompt 指定）；GitHub 未連接或過期時任務跳過執行、最長 72 小時後自行關閉。{: .doc}
- GitHub 推送受 repo 的分支保護/rulesets 約束（Anthropic git proxy 或自託管憑證）。{: .doc}
- Connectors：使用 claude.ai 帳號上的 MCP connectors（Slack、Linear…）；本機 `claude mcp add` 加的 MCP 伺服器不會出現，需改為 connector 或以 repo 內 `.mcp.json` 宣告（single-repo 任務且非 threads 執行時）。建立時預設帶入全部已連接 connectors，可刪減。{: .doc}
- 權限：執行期的權限提示採 Auto mode 預設（文件原文：Permission prompts during a run — auto mode）；Team/Enterprise 需 org Owner 開啟 Remote sessions capability 開關，Enterprise 另有「Chat and Cowork unified」方案分類。{: .doc}
- 用量與限額（以文件原文）：排程執行（含 one-off）100 次/小時/帳號；Run now／API 觸發／重新啟用 one-off 共享 30 次/小時/任務，且另有 100 次/小時/帳號上限；API 觸發另計 100 次/小時/帳號；GitHub 事件依官方 GitHub trigger 表計；皆不可購買超額。用量與互動 session 共用訂閱額度；訂閱上限內可啟用 usage credits 超額續跑；無 usage credits 則達上限即拒絕；訂閱暫停時任務 hold。{: .doc}
- 狀態：run 結果為 Succeeded/Failed/Cancelled；歷史列出現 Error/Cancelled 標記；失敗≠Claude 未完成工作，需開 session 讀 transcript；「Warnings under History」見文件。{: .doc}
- 組織開關：Team/Enterprise 由 Owner 於 Organization settings > Capabilities > Remote sessions 開關；關閉時 `/schedule` 不可用（Unknown command 或對應訊息）。{: .doc}
- 命名沿革：舊稱 routines；claude.ai/code/routines、`/routines` 別名、`/fire` API 端點與 `<routine-fire-payload>` payload tag、組織設定頁皆保留舊名。{: .doc}

# 使用者故事
作為維運／開發者，我想用一句話建立「每天 9 點 review 昨天合併的 PR」或「套件發新版時自動開升級 PR」這類任務，即使筆電關機也會執行，並能從 CLI 查詢上次為什麼失敗。

# 功能需求 (FR)
- FR-090-01：`/schedule`（含別名 `/routines`）必須以對話式流程蒐集 schedule/repositories/prompt 並建立任務；支援直接在參數給自然語言描述（含一次性時間）；未登入 claude.ai 時回明確錯誤且不建立任務。
- FR-090-02：必須支援三種觸發器：Schedule（預設檔＋自訂 cron，拒絕高於每小時頻率；支援一次性絕對時間，執行後自動停用）、API（每任務專屬端點＋bearer token，刪 token 即撤銷）、GitHub（repo 事件；CLI 新增需 v2.1.225+）。多個觸發器可並存。
- FR-090-03：Cron 語義：五欄位；裸五欄位視為 UTC；`CRON_TZ=` 前綴保留時區；編輯入口為網頁對話框 Custom 或 `/schedule update`。
- FR-090-04：必須提供 `/schedule list`（列出任務）、`/schedule update`（修改任務）、`/schedule run`（立即執行）；詢問 run 歷史時回傳最近執行清單、狀態與連結，並能讀取 run log 回答失敗原因（需 v2.1.227+）。
- FR-090-05：執行環境：每次全新 clone 目標 repo；預設自 default branch 開始（PR 事件且 PR repo 為第一 repo 時用 head commit）；產出推至 `claude/` 前綴分支（除非 prompt 指定）；GitHub 未連接/過期時跳過執行並於 72 小時後自動關閉任務。
- FR-090-06：Connectors：任務建立時帶入目前已連接的 claude.ai connectors，可增刪；本機 `claude mcp add` 的伺服器不得自動納入；single-repo 任務可改以 repo 內 `.mcp.json` 宣告（threads 執行除外）。
- FR-090-07：權限：run 內權限提示採 Auto mode；Team/Enterprise 需 Owner 開啟 Remote sessions capability，未開啟時任務不建立/不執行且給出明確訊息。
- FR-090-08：用量限制必須落地：scheduled 100/hr/帳號；Run now/API/re-arm 30/hr/任務且共用 100/hr/帳號；API fire 100/hr/帳號（獨立計）；超限行為＝排隊或拒絕（依類型），皆無超額購買。
- FR-090-09：run 狀態三態（Succeeded/Failed/Cancelled）+ History 標記（Error/Cancelled）；UI 不得把「Failed」呈現為「任務語意未完成」的等價物——須引導使用者開 session 檢視 transcript。
- FR-090-10：context/狀態持久：任務定義、connectors、環境、觸發器存於 claude.ai 帳號（非本機）；`--resume` 與本機檔案無關；刪除任務即刪除其雲端狀態。

# 非功能需求 (NFR)
- NFR-090-01：雲端任務不得存取使用者本機檔案系統；僅能存取任務設定的 repositories、connectors 與環境允許網路。
- NFR-090-02：網路存取受環境政策約束（預設 Limited + 套件管理 allowlist）；任何超限網域請求失敗並記錄（如 403/ENOTFOUND）。
- NFR-090-03：一次性任務執行後必須自動關閉並標記 Completed；重跑需顯式重新啟用。
- NFR-090-04：任務與執行紀錄留存於 Anthropic/自託管環境；oh-my-moda 若實作此功能，不得在本機額外留存含 token 的設定副本。

# 驗收條件（可測試）
- AC-090-01：`/schedule daily at 9am, list open PRs` 建立後，`/schedule list` 顯示該任務、觸發器為 Schedule、下次執行時間 ≈ 明早 09:00（本地時區）。
- AC-090-02：`/schedule` 帶「in 2 weeks, open a cleanup PR」→ 建立 one-off；到點執行一次後任務狀態 Completed 且不再觸發。
- AC-090-03：自訂 cron `0 */2 * * *` 可儲存；`*/30 * * * *`（每 30 分）被拒絕且訊息說明「不得高於每小時」。
- AC-090-04：未登入 claude.ai 時 `/schedule` 回明確錯誤；不建立任何任務。
- AC-090-05：任務設定 `/schedule update` 移除某觸發器後，該觸發器不再觸發任務（API token 刪除後，該端點 POST 回 401/404）。
- AC-090-06：GitHub 觸發：開啟一個符合條件的 PR → 任務被觸發且 session 以該 PR head commit 開始；GitHub 斷連 72 小時 → 任務自動關閉。
- AC-090-07：一小時內連續 101 次 scheduled run → 第 101 次排隊至下一小時；Run now 31 次 → 第 31 次被拒（30/hr/任務）。
- AC-090-08：run 內嘗試連線未在環境 allowlist 的網域 → 失敗且 run 內可見錯誤；`claude.ai` 上游資料不落地本機。

# 相依
- REQ-088-loop-scheduled-tasks（區分 session 內排程與雲端排程）。
- REQ-062-background-session-commands / REQ-084-agent-view（run session 的 UI 呈現參考）。
- REQ-066-mcp-subcommand（connectors 與 MCP 的關係）。
- REQ-002-permission-mode（Auto mode 權限語義）。
- 雲端基礎設施（Anthropic 託管或自託管環境）——oh-my-moda 若要支援，需另開架構決策（見開放問題）。

# 建議里程碑
M3 — 雲端排程依賴 claude.ai 帳號與雲端執行環境；若 oh-my-moda 定位為本地/自託管 CLI，本功能可能僅需「對接 claude.ai routines API」而非自建排程器。

# 開放問題
- oh-my-moda 的定位：是否要實作雲端排程（需 Anthropic 託管或自建 runner），還是僅對接 claude.ai `/routines` API、或乾脆只做 REQ-088 的 session 內排程？需 lead/user 決策。
- GitHub trigger 的 webhook 驗簽與租戶隔離如何處理（若自建）？
- 雲端 run 的成本計量（subscription usage vs API 帳單）在 oh-my-moda 的呈現方式？
