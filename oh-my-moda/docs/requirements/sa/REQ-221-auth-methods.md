# REQ-221：ommd 登入功能（opencode ∩ omp，moda API key 為預設）

**狀態：** 改寫版（2026-12-10，SA）。取代 2026-12-08／94069884 版本；舊版把 opencode 誤寫為 Claude Code，且沒有完成交集查證，作廢。
**取代：** REQ-064（命令外形保留，Anthropic 帳號選項作廢）、REQ-079（作廢）、REQ-101（作廢，裝置碼併入本 REQ）。詳見〈與現有 REQ 的關係〉。

**2026-12-24 修訂（PM 裁決，SA-365 可行性結論）：** 第二階段只採用供應商條款允許的方式。「opencode 與 omp 都支援」不再是採用的依據，下方對照表保留為歷史紀錄。

| 方式 | 狀態 |
|---|---|
| M3 GitHub Copilot | 等 SA-367 技術評估。GitHub 只允許經 Copilot SDK 使用；client ID 須自行註冊 |
| M4 ChatGPT 訂閱 | 改用 OpenAI 官方流程，條文在 REQ-324（SA-366）。本檔關於 M4 的 provider id、client ID、scope、回呼位址不再適用 |
| M5 GitLab Duo | 暫緩：沒有供外部 CLI 使用的公開模型 API |
| M6 SuperGrok | 暫緩：找不到官方允許第三方使用訂閱的文件 |

依據與網址見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-multi-provider-sa.md 。GitLab、xAI 公布允許的方式後再議。

# 使用者原話（來源）
- 2026-12-08：「是登入哪個 系統？」→「登入則參考 opencode, omp 的交集，都列支援。」
- 2026-12-08：「moda api key 的方式也是預設支援」
- 相關前置裁示：2026-12-06「還是採用 opencode 的作法。因為 claude code 本來就是想綁死自己的 model」（provider 與 model 分離）；同日「需寫明變數要用 OMMD_ or ommd_，不可用 ANTHROPIC_」（handoff/OMMD-PROVIDER-moda-lead.md 補充 4、5）。

# 對標 Claude Code 的例外（理由，待 PM 核准）
- **例外範圍：登入對象與登入方式。** Claude Code 的 `auth login` 只能登入 Anthropic 帳號體系，包括 `--claudeai`、`--console`、`--sso` 與 `setup-token`。ommd 的 provider 依使用者裁示採 opencode 設計，所以登入方式改以 opencode 與 omp 的交集為準，再加上 moda API key（使用者指定為預設）。
- **其餘照 Claude Code：** 命令外形 `ommd auth login|logout|status`、`status` 預設 JSON 並支援 `--text`、互動斜線命令 `/login`、`/logout` 都依 Claude Code（`claude auth --help` 原文，見 REQ-064）。

# 查證：opencode 與 omp 的登入方式
**基準版本：** opencode v2.5.0（anomalyco/opencode，2026-12-09 發布）；omp 19.4.1（oh-my-pi，can1357/oh-my-pi，本機 `/home/ubuntu/.local/bin/omp`）。差異處另註 opencode v1.x。「交集」的判定條件是兩者現行版本都提供同一 provider 的同類流程。

| # | 登入方式 | opencode v2.5.0 | omp 19.4.1 | 交集 |
|---|---|---|---|---|
| 1 | 貼上 API key，存入憑證庫（任意 provider） | `/connect`／`opencode auth login` 的 "API key" 方法存入 DB（docs opencode.ai/docs/providers；v1 `packages/opencode/src/cli/cmd/providers.ts` L429-436，`type:"api"`） | `/login` 對約 60 個 provider 走 `login "api-key"`，存入 `agent.db`（`pi-catalog/src/compat/rules/auth/*.kdl`，例：`litellm.kdl`） | **支援** |
| 2 | 環境變數提供 API key | 支援；`auth list` 會列出已設定的環境變數（v1 providers.ts L214-250；v2 type `environment`） | 支援；`omp --help`「Environment Variables」段 | **支援** |
| 3 | GitHub Copilot 裝置碼（RFC 8628，含 GitHub Enterprise 網域） | `https://<domain>/login/device/code`，scope `read:user`（v1 `plugin/copilot.ts` L146-296；v2 `packages/core/src/plugin/provider/github-copilot.ts`） | 先詢問 Enterprise 網域，再發裝置碼請求（`github-copilot.kdl`；`pi-ai/src/registry/oauth/github-copilot.ts` L91,189） | **支援** |
| 4 | OpenAI ChatGPT Plus/Pro：瀏覽器 OAuth（PKCE S256、loopback 回呼），可改貼回呼 URL | "Sign in with ChatGPT"：127.0.0.1 loopback，可改貼 redirect URL（v2 `plugin/provider/chatgpt.ts` L22-26,131-174） | `openai-codex`：PKCE，`localhost:1455/auth/callback`；`/login <redirect URL>` 可貼回呼（`openai-codex.kdl` L4-16；`slash-commands/builtin-session.ts` L675） | **支援** |
| 5 | GitLab Duo：OAuth PKCE，loopback 8080（含 self-hosted） | 127.0.0.1:8080/callback；`GITLAB_INSTANCE_URL`（v2 `plugin/provider/gitlab.ts`） | `gitlab-duo`：PKCE，localhost:8080（`gitlab-duo.kdl` L4-12） | **支援** |
| 6 | xAI SuperGrok：OAuth 裝置碼 | "SuperGrok Subscription" 裝置碼（v2 `plugin/provider/xai.ts`） | `xai-oauth` 裝置碼（`xai-oauth.kdl` L5） | **支援** |
| 7 | Anthropic Claude Pro/Max OAuth | **無**：v1.3.0（PR #18186，2026-03-19）應 Anthropic 法律要求移除；v2 只能委派 `claude auth login`，opencode 不持有 token（`plugin/provider/claude-agent/integration.ts` L11-25） | 有（`anthropic.kdl` L6-30） | 不在範圍 |
| 8 | ChatGPT 裝置碼 | v1 "headless" 有（v1 `plugin/codex.ts` L500-615）；**v2 無** | 有（`openai-codex-device.kdl`） | 不在範圍（現行 opencode 已無） |
| 9 | Google 訂閱 OAuth | "Google AI Ultra"（DPoP 綁定，`google-ai-plan.ts`） | `google-gemini-cli`、`google-antigravity`（Cloud Code Assist／Antigravity） | 不在範圍（產品與端點不同）；Gemini API key 由 #1、#2 涵蓋 |
| 10 | 企業 well-known URL（`auth login <url>`，執行 `auth.command` 取 token） | 有（v1 providers.ts L279-303；v2 `wellknown/plugin.ts`） | 無 | 不在範圍 |
| 11 | OpenCode Zen／Go 帳號裝置碼 | 有（v2 `plugin/provider/opencode.ts`） | 無 | 不在範圍 |
| 12 | Cursor、Devin、Kimi、Factory、Perplexity、Kiro、Z.ai 等訂閱登入 | 無 | 有（`cursor.ts`、`devin.kdl`、`kimi-code.kdl` 等） | 不在範圍 |
| 13 | 雲端憑證鏈（AWS／GCP ADC／Azure CLI） | 有（docs/providers） | AWS_*、`GOOGLE_APPLICATION_CREDENTIALS` 環境變數 | 不在範圍：屬 provider 轉接（Bedrock／Vertex），不屬登入功能；要做時另立 REQ |

**命令入口與儲存方式的對照（作為設計依據，不列入支援清單）：**
- 登入：opencode `auth login [target] --method`、TUI `/connect`；omp `omp login [PROVIDER]`、`/login`。
- 登出：opencode `auth logout`；omp 只有 `/logout`。
- 狀態：opencode `auth list`；omp 沒有對應命令（只有 `omp token --list`、`/usage`）。
- 儲存：兩者都用 SQLite 並設 0600。omp 另把目錄設 0700，並可選用 AES-256-GCM 加密（`pi-ai/src/auth/sqlite-credential-store.ts` L595,602）。
- 撤銷：opencode v2 登出時會向 provider 撤銷 token（ChatGPT、GitLab、xAI）；omp 19.4.1 的 signOut 表是空的，只刪本機憑證。

# ommd 現況（2026-12-10 核對 main）
- 沒有 `auth` 子命令。`--device-code-flow` 是模擬實作：寫死 URL 與代碼、沒有發 HTTP 請求（`crates/oh-my-moda-agent/src/device_code_flow.rs`），已由 SA-205-exclude-pm 標 Redo。
- moda 金鑰的取用順序：settings `model.api_key` → `OMMD_AUTH_TOKEN` → `OMMD_API_KEY` →（REQ-184 舊名後備）→ `MODA_API_KEY`（`crates/oh-my-moda-config/src/settings.rs:1041`）。

# 功能需求 (FR)
**支援的登入方式（provider id 暫定，實際名稱由 Lead 依 provider 設定鍵定案）：**

| 方式 | provider | 流程 | 對照表 |
|---|---|---|---|
| M0 | `moda` | API key（**預設**；不受交集限制） | 使用者 2026-12-08 |
| M1 | 任何已設定的 `providers.<id>` | 貼上 API key | #1 |
| M2 | 同上 | 環境變數 | #2 |
| M3 | `github-copilot` | 裝置碼，可輸入 GitHub Enterprise 網域 | #3 |
| M4 | `chatgpt`（ChatGPT Plus/Pro） | OpenAI 官方的動態註冊流程，見 REQ-324 | #4（client ID 與端點不採用） |
| M5（暫緩） | `gitlab` | OAuth PKCE loopback，可設 self-hosted instance URL | #5 |
| M6（暫緩） | `xai`（SuperGrok） | 裝置碼 | #6 |

- **FR-221-01 預設：** 完全沒有登入、也沒有憑證庫時，ommd 依現行金鑰鏈使用 moda API key（M0）。只設 `OMMD_API_KEY`（或現行鏈中任一來源）的使用者，行為逐位元不變。
- **FR-221-02 `ommd auth login [--provider <id>] [--method <api-key|oauth|device>]`：**
  - TTY 且未給 `--provider`：列出可選 provider，`moda` 排第一且為預設選項。
  - API key 方法（M0、M1）：TTY 下以不回顯的提示讀入；非 TTY 時從 stdin 讀一行（例：`printf '%s\n' "$KEY" | ommd auth login --provider moda`）。**不得提供以命令列參數傳入金鑰的方式**，因為 argv 會出現在 `ps` 與 shell history。
  - 再次登入同一 provider 會覆寫既有憑證，等於「更新」。
- **FR-221-03 OAuth 流程（M4、M5）：**
  - 使用 PKCE S256、`state` 驗證、127.0.0.1 loopback 回呼。
  - 無法開啟瀏覽器（無 DISPLAY／WAYLAND_DISPLAY、SSH）時印出授權 URL，接受使用者貼上回呼 URL 或授權碼。
  - 有 refresh token 時，在到期前自動刷新；刷新失敗時明確提示 `ommd auth login --provider <id>`。
- **FR-221-04 裝置碼流程（M3、M6）：** 印出驗證 URL 與 user code，依伺服器回傳的 `interval` 輪詢，並正確處理 `authorization_pending`、`slow_down`、`expired_token`、`access_denied`。M3 先詢問網域，預設 github.com。
- **FR-221-05 `ommd auth logout [--provider <id>]`：**
  - 未給 `--provider`：刪除憑證庫中全部憑證，與 Claude Code「登出」語意一致。給了只刪該 provider。
  - 冪等：沒有憑證時印「已是登出狀態」，exit 0。
  - 不改動環境變數與設定檔中的金鑰；之後 `auth status` 會如實顯示仍生效的來源。
  - 向 provider 撤銷 token：M4 必做（REQ-324 FR-324-16）；其他供應商可選做，不列入驗收。
- **FR-221-06 `ommd auth status [--json|--text]`：** 預設輸出 JSON，至少包含下列欄位：
  - `loggedIn`（bool）；
  - `activeProvider`（目前模型所屬 provider）；
  - `method`（`api-key`｜`oauth`｜`device`｜`none`）；
  - `source`：`config:<檔案路徑>`｜`credential-store`｜`env:<變數名>`｜`none`。變數名與路徑可以顯示，**值不得顯示**；
  - `credentials`：陣列，每筆含 `provider`、`method`、非機密帳號識別（如 email／login，可省略）、`expiresAt`（OAuth）。
  - 只讀本機狀態，不發網路請求。未登入也 exit 0。
- **FR-221-07 互動斜線命令：** `/login`、`/logout` 的語意與 FR-221-02、FR-221-05 相同。登入成功後本 session 立即生效，不需重啟。
- **FR-221-08 優先順序：** 憑證綁定 provider id；請求只使用「目前模型所屬 provider」的憑證，不跨 provider 套用。同一 provider 內依下列順序，先命中者生效：
  1. 設定檔明確指定的金鑰：`providers.<id>` 的 apiKey（含 `{env:VAR}`），moda 另含相容鍵 `model.api_key`；SA-181 的 `apiKeyHelper` 也屬這一層，排在靜態金鑰之後。
  2. 憑證庫中的 OAuth／裝置碼憑證。
  3. 憑證庫中以 `auth login` 存入的 API key。
  4. 環境變數。moda 依現行順序 `OMMD_AUTH_TOKEN` → `OMMD_API_KEY` → `MODA_API_KEY`；其他 provider 用 `providers.<id>.env` 列出的變數（REQ-323 FR-323-12），不得退回 moda 的變數。
  - 依據：omp `pi-ai/src/auth/cascade.ts` L90-104 的順序是「設定檔 > 已存 OAuth > 已存 key > env」；opencode v1 是設定檔 apiKey 優先、auth.json 覆蓋 env，v2 文件寫「已存帳號優先於環境連線」。兩者在「明確設定 > 登入存檔 > 環境變數」一致。
  - 相容性：現有使用者沒有憑證庫，所以第 2、3 層是空的，結果與現行鏈相同（FR-221-01）。
- **FR-221-09 憑證庫：**
  - 位置在使用者層 ommd 目錄，建議 `~/.ommd/.credentials.json`，對應 Claude Code 的 `~/.claude/.credentials.json`；格式（檔案或 SQLite）由 Lead 定。（PM 2026-12-31，D-361：改為 `~/.ommd/auth/credentials.json`，沙箱隱藏整個 `auth/` 目錄；舊路徑自動搬移並繼續隱藏。）
  - 以「寫暫存檔再 rename」的方式原子寫入；登入失敗、逾時或取消時不得留下半完成的憑證。

# 非功能需求 (NFR)
- **NFR-221-01：** 憑證值（API key、access／refresh token、授權碼、PKCE verifier）的任何部分都不得出現在：stdout／stderr、日誌、錯誤訊息、`auth status`、panic 訊息、環境傾印、會話記錄（transcript）、遙測。
- **NFR-221-02：** 憑證檔權限 0600，所在目錄 0700，擁有者為執行使用者。啟動時若發現權限比這寬，要警告，並在下次寫入時修正。
- **NFR-221-03：** 登入流程預設 5 分鐘逾時；Ctrl-C 取消。逾時、取消、網路失敗、provider 拒絕要各有明確訊息與非 0 exit code。
- **NFR-221-04：** `auth status` 不發網路請求，在本機 100 ms 內完成。
- **NFR-221-05：** loopback 回呼只綁 127.0.0.1，完成或逾時即關閉，`state` 不符就拒絕。
- **NFR-221-06：** 只讀 `OMMD_*` 變數與 ommd 自己的設定鍵，不新增讀取 `ANTHROPIC_*`（使用者 2026-12-06）。REQ-184 舊名後備的去留不在本 REQ 範圍。

# 驗收條件（qa 沙盒黑箱）
**前置：** 沙盒使用獨立 HOME（`HOME=$(mktemp -d)`）。moda 金鑰由啟動腳本匯出到 `OMMD_API_KEY`，不落地、不印出（handoff/OMMD-PROVIDER-moda-lead.md 補充 8）。「送一句話」指 `ommd -p "reply OK"`。

**第一階段（M0、M1、M2＋命令與憑證庫；現在即可實測）**
- **AC-221-01（不退化）：** 只設 `OMMD_API_KEY`、沒有憑證庫 → `ommd -p` 取得 moda 回應；`ommd auth status` 輸出 JSON，`loggedIn:true`、`activeProvider:"moda"`、`method:"api-key"`、`source:"env:OMMD_API_KEY"`，exit 0。
- **AC-221-02（未登入）：** 沒有任何金鑰 → `auth status` 為 `loggedIn:false`、`source:"none"`，exit 0；`ommd -p` 報錯並提示 `ommd auth login`，exit ≠ 0。
- **AC-221-03（登入生效）：** 不設環境變數，執行 `printf '%s\n' "$K" | ommd auth login --provider moda`（K 由腳本從沙盒變數取得）。預期：exit 0；`stat -c %a ~/.ommd/.credentials.json` 為 `600`、目錄為 `700`；`auth status` 的 `source:"credential-store"`；`ommd -p` 取得回應。
- **AC-221-04（優先順序）：** 憑證庫存有效金鑰，同時設 `OMMD_API_KEY=invalid` → 請求成功（憑證庫優先於 env）。反過來，在 settings 設 `providers.moda` apiKey 為 invalid 而憑證庫為有效金鑰 → 請求失敗，且 `auth status` 的 `source` 以 `config:` 開頭（設定檔優先）。
- **AC-221-05（更新）：** 以另一個無效金鑰再次登入 → `ommd -p` 失敗（已覆寫）；再用有效金鑰登入 → 成功。
- **AC-221-06（登出失效）：** `ommd auth logout` → exit 0、憑證檔已無 moda 憑證、`auth status` 為 `loggedIn:false`、`ommd -p` 失敗；再執行一次 logout 仍 exit 0（冪等）。
- **AC-221-07（不洩漏）：** 跑完 AC-01 至 AC-06 後，`rg -F "$K"` 掃沙盒 HOME 下除憑證檔以外的所有檔案（日誌、transcript、設定）、全部 stdout／stderr 擷取檔、`ommd auth status --text` 輸出 → 0 筆。`ps -eo args` 擷取（登入期間）也不含 K。
- **AC-221-08（取消不殘留）：** TTY 下執行 `ommd auth login --provider moda`，在提示時送 Ctrl-C → exit ≠ 0，且憑證檔不存在或內容不變。
- **AC-221-09（斜線命令）：** 互動模式 `/login` 選 moda、貼上金鑰，同一 session 立即可送出；`/logout` 後送出失敗並提示登入。

**第二階段（需要對應 provider 轉接與真實帳號；M4 改用 REQ-324 的驗收，M5、M6 暫緩）**
- **AC-221-10：** 對每個 provider：`ommd auth login --provider <id>` 完成真實登入（裝置碼：在瀏覽器輸入 user code；OAuth：無 DISPLAY 時以貼回呼 URL 完成）→ `auth status` 列出該憑證與 `expiresAt` → 選該 provider 的模型，`ommd -p` 取得回應 → `auth logout --provider <id>` 後送出失敗。
- **AC-221-11：** OAuth 回呼送錯誤的 `state` → 拒絕，且不寫入憑證（swe 以本機假 OAuth 伺服器在測試中驗證，qa 抽驗測試存在且 `cargo test` 通過）。
- **AC-221-12：** 裝置碼輪詢收到 `slow_down` 時加大間隔，收到 `expired_token` 時明確報錯（同上，以假伺服器測試）。

# 相依
- REQ-011 config-layers（設定層）、REQ-184 ommd-naming（`OMMD_*` 變數名）、provider 與 model 分離的 REQ（handoff/OMMD-PROVIDER-moda-lead.md 補充 4 至 8）。
- 第二階段的前提：ommd 已有對應 provider 的請求轉接，ChatGPT 使用 REQ-323 的 Responses 協定（不使用 Codex 後端），GitHub Copilot 待 SA-367 評估。目前 ommd 只有 moda provider，所以 M3 至 M6 的「登入」在轉接完成前沒有可用的模型。轉接要另立 REQ，由 PM 決定是否立案與排序。
- SA-181 apiKeyHelper：優先順序位置依 FR-221-08 第 1 層。

# 與現有 REQ 的關係（交 PM 裁決）
| 項目 | 處置建議 | 理由 |
|---|---|---|
| REQ-064 auth-command | **由 REQ-221 取代**：保留 `auth login`／`logout`／`status` 與 `--json`／`--text`；`--claudeai`、`--console`、`--email`、`--sso` 作廢 | 這些選項只對 Anthropic 帳號有意義，不在交集內 |
| REQ-079 setup-token | **作廢** | 需要 Claude 訂閱（Anthropic OAuth），交集外（#7） |
| REQ-101 device-code-flow | **作廢**，裝置碼併入 FR-221-04（M3、M6） | 兩工具都以 `login` 子命令選方法，沒有全域 `--device-code-flow` 旗標 |
| SA-064 與 SA-084 | 兩列重複（都指向 REQ-064），**併入 SA-221 後關閉** | 同一需求 |
| SA-090（setup-token） | **關閉（不做）** | REQ-079 作廢 |
| SA-205（device code，Redo） | **關閉，改由 SA-221 第二階段承接**；`--device-code-flow` 模擬碼建議移除（由 Lead 裁決） | 模擬實作沒有實質功能，旗標在 opencode 與 omp 都沒有對應 |
| SA-181（apiKeyHelper） | **保留**，依 FR-221-08 排入第 1 層 | Claude Code 對齊功能，與登入方式獨立 |
| backlog SA-221 列描述 | 更正「opencode（Claude Code）」為「opencode（sst/anomalyco）」 | 舊版事實錯誤 |

# 建議里程碑
- M1：第一階段（M0 至 M2、命令、憑證庫、優先順序）。不依賴新 provider，可以立刻實作與實測。
- M2：第二階段。M4 為 SA-366，排在 REQ-323 第 2 批之後；M3 等 SA-367；M5、M6 暫緩。

# 開放問題
- 無。原 OQ-1 至 OQ-4 已由對照表與 FR-221-06、FR-221-08 定案。第二階段真實帳號驗收需要 ChatGPT Plus/Pro、GitHub Copilot、GitLab Duo、SuperGrok 付費帳號，屬資源與合約成本，由 PM 經 coordinator 上報使用者，不影響第一階段。
