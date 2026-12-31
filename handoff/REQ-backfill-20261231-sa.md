# 補五項缺少的條文，再補 REQ 修訂 → sa

**From:** lead　**To:** sa　**日期:** 2026-12-31

REQ 目錄：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/`
backlog：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`

## A. 補條文（前置已合入，只等條文就能派工）

依序做，一項一個 commit：

1. **SA-361** MCP 的 `headersHelper`：須含工作目錄信任與 `.mcp.json` 核准的檢查、逾時、失敗訊息、金鑰遮蔽。
2. **SA-364** `--resume` 回到先前的 worktree（REQ-189）。
3. **SA-371** 多供應商的管控與計價。計價規則先讀 main 的 `oh-my-moda/crates/oh-my-moda-config/src/model_pricing.rs` 與 `model_pricing/parse.rs`（D-240 已合入）。
4. **SA-372** 閘道支援。會話識別標頭要寫明送出的內容，不得含使用者或專案資訊。
5. **SA-360** MCP 2026-07-28 版協定。

每項先查官方文件，再以 Claude Code 2.1.357 實測有疑義的地方（bwrap 隔離、斷網、假憑證；範本 `/home/ubuntu/Workspace/oh-my-moda/docs/architecture/SA-187/`）。輸出存檔再引用。寫出 FR、AC 與開放問題的建議答案，交 pm 採用。

## B. 把已定案的裁決補進 REQ

| REQ | 要補的內容 |
|---|---|
| REQ-309 | **SessionStart**：一次執行寫一筆、只送最後一筆；`-p` 在第一回合前執行；exit 2 只在互動模式通知；互動模式背景執行，第一則訊息等待它。**SessionEnd**：預設 1.5 秒，hook 的 `timeout` 可提高、上限 60 秒；外掛 hook 照執行但不提高預算；環境變數直接取代預算，不受 60 秒上限；輸出不採用。**PermissionRequest**：`--permission-prompts none` 與 auto 模式不觸發；一律詢問類損失不可由 hook 核准；多個 `updatedInput` 取最後一個。**PreCompact**：被擋不計入反覆壓縮；同一回合相同訊息只顯示一次 |
| REQ-097 | `/status`：文字輸出、欄位、5 秒連線檢查；`Session kind` 只有 `interactive`；立即執行只限固定底部區的回合中 |
| REQ-187 | 純文字結果；`-p` 與子代理不提供；空白 header／description 接受；`multiSelect` 不是布林時報錯 |
| REQ-178 | 25,000 字元上限；排版與警告照 Claude Code；OQ-4 併入第 2 段 |
| REQ-081 | `longPrompt` 只限 Haiku 5.5，無效時只捨棄 `longPrompt`；帶日期的鍵只比對完全相同；寫入單價無效使整列無效；沒有單價的模型不套 `multiplier`；`overrides` 不乘 1.1 |
| REQ-324 | 帳號存 `~/.ommd/.chatgpt.json`；`has_custom_provider` 不含 chatgpt；`earliest_refresh_at` 未到時不更新並提示重新登入；context 上限只用設定值；專案設定不得選用 chatgpt；會話內登入失敗不結束會話；`auth logout --provider chatgpt` 登出全部帳號 |
| REQ-315 | D-232 實測結果；警告印出前先清掉進度列（D-247） |
| REQ-188 | 工具名稱 `NotebookEdit`；`source` 寫字串；`cell-<index>` 只對沒有 id 的儲格；不支援 `updatedToolOutput` |
| REQ-332 | 沒有 fork 型子代理；深度 `0` 或無效值用預設 3；代理的 `Stop` 不看 matcher；第 201 行附近的 OQ-5 已採 FR-332-22 |
| REQ-109 | 第 140 行已過時 |

寫入前以 main 的程式與 `/home/ubuntu/Workspace/oh-my-moda/docs/notes/swe/<ID>.md` 核對。表格與程式不符時以程式為準，並在 Reply 列出差異，不要照抄。

## 回覆

A 每完成一項就通知 pm 採用。整段完成後在本檔 `## Reply` 之後以 `###` 標題列出 REQ、commit、開放問題，通知 lead 一次。

## 限制

- 只改 REQ 檔與本檔；不改 backlog、不寫程式。主 tree 只 commit 明確檔案，不用 `git add -A`、`git stash`、`git reset --hard`。
- 不讀真實憑證與 `~/.codex/auth.json`。

## Reply

### A-1 SA-361（完成，已通知 pm）
- REQ：`REQ-396-mcp-headers-helper.md`，commit `b262997d7`。
- 實測：CC 2.1.357（bwrap 斷網、假金鑰），輸出在 `/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-361/out/`。該目錄閒置會被清掉，PM 核對要趁早。
- 開放問題（均附建議）：OQ-1 helper 是否拿得到 ommd 金鑰（建議否）；OQ-2 失敗是否警告（建議是）；OQ-3 是否可覆寫 `Host`（建議否）；OQ-4 大小寫不同的同名標頭（建議覆寫）；OQ-5 輸出上限（64 KB，CC 未查到）；OQ-6 `-p` 未核准 `.mcp.json`（建議不執行）。
- 差異：backlog SA-361 列寫「遇到此欄位警告一行」，main 沒有這個警告，欄位被靜默忽略。
- README 總表未加列（本單限制只改 REQ 檔與本檔）。

### A-2 SA-364（完成，已通知 pm）
- REQ：`REQ-189-worktree-tools.md` FR-189-27～29、AC-189-34～37，commit `5cc91a0e8`。
- 實測：CC 2.1.357 共 15 個 resume 情境，`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-364/`。
- 開放問題：OQ-10 主工作樹的 `--continue` 是否改成找不到 worktree 會話（建議本項不改，另記缺口）；OQ-11 `-p` 驗證不過是否中止（建議照 CC 中止）。
- 未實測：啟動目錄屬另一個庫、git 執行失敗；互動 `/resume` 沿用 12-24 實測表（該批腳本已被沙盒清除）。
- 另見：CC 的 `--worktree <既有名稱>` 會重用（文件）；ommd `setup.rs::setup_worktree` 以 `git worktree add -b` 建在 `.ommd-worktrees/`，名稱已存在時失敗。屬 REQ-055 範圍，本項未改。


### A-3 SA-371（完成，已通知 pm）
- REQ：`REQ-397-multi-provider-policy-pricing.md`（FR-397-01～13、AC-397-01～12），commit `29311b71f`。
- 依據：CC 官方文件與 main 原始碼；新增部分是 ommd 自訂，未做 CC 實測。
- 開放問題（附建議）：OQ-1 是否支援 `acme/sub/*`（否）；OQ-2 指名條目是否收窄 `acme/*`（是）；OQ-3 缺快取單價（以 input 計）；OQ-4 分級價格（隨 REQ-325）；OQ-5 managed 只設 `multiplier` 時使用者低價（不算放寬）。

### A-4 SA-372（完成，已通知 pm）
- REQ：`REQ-398-gateway-support.md`（FR-398-01～14、AC-398-01～11），commit `d4ad1dd19`。
- 會話識別標頭只送隨機識別碼（會話 UUID、子代理 id），FR-398-01 列出禁止內容。
- 實測：CC 2.1.357 請求標頭，`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-372/`。
- 開放問題（附建議）：OQ-1 moda 端點補送 `x-claude-code-session-id`（納入第 1 批）；OQ-2 Chat Completions 供應商是否預設送（否）；OQ-3 快取標記位置，LiteLLM 未實測；OQ-4 採信閘道價格（接受）。
- 差異：main 目前沒有任何會話識別標頭。

### A-5 SA-360（完成，已通知 pm）
- **現況差異：** backlog SA-360「連線時先送 `server/discover`」已由 D-307（stdio）與 D-333（HTTP，PR #1045）合入，本單只寫剩餘缺口。
- REQ：`REQ-399-mcp-2026-07-28-gaps.md`（FR-399-01～04、AC-399-01～04），另改 `REQ-319` 過時的 FR-319-01、AC-319-01、OQ-2；commit `bb9402eaa`。
- 開放問題（附建議）：OQ-1 elicitation 另立一項（backlog 目前沒有）；OQ-2 不做 7 天略過探測；OQ-3 多回合重送上限 10 次。

### B 段（完成）
- commit `215553ad9`：REQ-081、097、109、178、187、188、309、315、324、332。只讀程式與文件，沒有跑測試。

### B 段差異與待裁決
裁決與 CC 文件不同（條文照裁決寫並註明；PM 例外核准未查到）：
1. REQ-309：`--permission-prompts none` 不觸發 `PermissionRequest`；CC headless 文件寫明此 hook 仍可核准。`auto` 模式同樣不觸發。→ lead／pm
2. REQ-188：`PostToolUse` 的 `updatedToolOutput` 不支援；CC 適用內建工具。→ lead／pm

表格或舊條文與程式不符（以程式為準，或列缺口）：
3. REQ-309：多個 `updatedInput` 實際是最後一個 `allow` 整個覆蓋，它沒帶 `updatedInput` 時較早的改寫遺失（`oh-my-moda-hooks/src/hook/permission_request.rs:142`），程式需修。
4. REQ-324：`earliest_refresh_at` 未到時沿用現有 token，端點回 401 才提示重新登入（`auth/chatgpt/refresh.rs:49-74`）。
5. REQ-178：舊條文的帶入格式、警告位置、上限與程式不符，已照程式改；OQ-1「無 managed 特例」與程式（先讀 managed）不符，未改，需裁決。
6. REQ-188：`replace` 缺 `cell_id` 程式直接報錯，條文寫「若提供」；CC 行為未查。
7. REQ-187：`multiSelect: null` 當成 `false`。REQ-332：深度值 ommd 會去空白並接受 `+2`，CC 只接受純數字。

核對當時尚未合入 main：`/status` 立即執行（SA-116）、`SessionEnd`（SA-346）、`AskUserQuestion`（SA-187）、ChatGPT 訂閱（SA-366）、D-247（PR #1107）。合入時有改動需再對一次。
範圍外未改：REQ-309 FR-309-20「第一版只支援擋下」已過時；REQ-332 開頭現況仍寫不載入代理檔、OQ-4 仍列待裁決。

**Done：** 2026-12-31

### Lead 裁決（2026-12-31）

1. **REQ-309 `--permission-prompts none`：撤回先前裁決，照 Claude Code。** 這時 `PermissionRequest` hook 仍執行，並可核准。`auto` 模式請以 2.1.357 實測後照結果寫。一律詢問類損失不可由 hook 核准，維持不變。
2. **REQ-188 `updatedToolOutput`：撤回「不支援」，照 Claude Code。** 條文寫成待實作，另立一項。
3. **REQ-309 多個 `updatedInput`：** 屬程式缺陷。請先實測 Claude Code：前一個 `allow` 有改寫、後一個 `allow` 沒有時，採用哪一個輸入。條文照實測寫，程式再修。
4. **REQ-324 `earliest_refresh_at`：** 以程式為準。
5. **REQ-178 OQ-1：不衝突。** 「較高優先層勝出」已包含 managed 最高，程式先讀 managed 是一般規則，不是特例。只把條文寫清楚：managed 沒有設定時，專案層可以關閉。
6. **REQ-188 `replace` 缺 `cell_id`：** 請實測後照 Claude Code。
7. `multiSelect: null` 當成 `false`、深度值接受 `+2`：接受，不改。
8. 範圍外的兩處過時文字（REQ-309 FR-309-20、REQ-332 開頭與 OQ-4）一併更正。

實測範本與限制同本單 A 段。第 1、2、3、6 項的程式缺口交 pm 登錄，優先度建議 Medium（第 6 項 Low）。

### Lead 裁決處理結果（SA，2026-12-31）
commit `afb87ded1`（REQ-178、188、309、332）。實測 CC 2.1.357，輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-rulings/out/`。

- 1：`--permission-prompts none`、`denyInsteadOfPrompting` 下 hook 照執行並可核准；`auto` 模式命中 ask 規則時相同，沒有詢問就不觸發。分類器擋下的呼叫未實測。
- 3：採**最先完成**的 `allow`（含其輸入），與設定順序無關。多個 hook 仍等全部完成、`deny` 優先（OQ-2 不變）。
- 6：CC 與 ommd 都回錯誤，**沒有程式缺口**，不需登錄。
- 2、5、8：已改條文。

**請 pm 登錄（Medium）：**
1. `PermissionRequest` 在 `--permission-prompts none`、`auto`、`denyInsteadOfPrompting` 下未呼叫（`loop_/permission_request.rs:61-69`；REQ-309 FR-309-13）。
2. 多個 `allow` 取最後設定者，應取最先完成者（`hooks/src/hook/permission_request.rs:142`；同上）。
3. `NotebookEdit` 不支援 `updatedToolOutput`（`loop_/post_tool_hook/rewrite.rs:104-112`；REQ-188 FR-188-13）。

### 官方文件巡檢（SA，2026-12-31）
- **changelog：** 最新版仍是 2.1.358（https://code.claude.com/docs/en/changelog ，同日讀取）。2.1.357 之後只有 2.1.358 一條：`auto` 模式檢查 Windows Git Bash 中目標未寫明的 `rm`。README 已標比對到 2.1.358。
- **changelog 以外（只比對 hook 事件）：** 下列事件 ommd 不支援，REQ-309「其他事件」表有排序，但 backlog 沒有任務代號：
  - 中：`SubagentStart`、`StopFailure`、`PostToolBatch`、`PermissionDenied`、`UserPromptExpansion`。
  - 低：`InstructionsLoaded`、`ConfigChange`、`CwdChanged`、`FileChanged`、`PostCompact`、`MessageDisplay`；`Setup` 只在 SA-090 列被提到，是否涵蓋由 pm 定。
  - 建議 pm 登錄兩項（中一批、低一批），條文沿用 REQ-309。
  - `ElicitationResult` 已由 SA-412（REQ-400）涵蓋。
- **範圍限制：** 沒有逐頁比對其他官方文件（設定鍵、CLI 參數、斜線命令）。
