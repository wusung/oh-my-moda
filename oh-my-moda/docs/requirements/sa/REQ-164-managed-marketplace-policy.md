# 功能描述
為 ommd 的 managed settings 層新增「外掛市集（plugin marketplace）政策」鍵：`extraKnownMarketplaces`（受管註冊）、`strictKnownMarketplaces`（允許清單）、`blockedMarketplaces`（封鎖清單）、`enabledPlugins` 的受管鎖定、`disableSideloadFlags`、`disableCommandPluginSources`、`pluginSuggestionMarketplaces`、`pluginTrustMessage`、受管 `autoUpdate` 鎖定，以及 `skills-dir`／`hostPattern`／`pathPattern` 來源語意。組織管理員可在 managed settings 宣告這些政策，ommd 於啟動與外掛生命週期操作（install／update／refresh／auto-update）時強制執行；使用者不可於較低優先序範疇（user／project／local）覆寫。

# Claude Code 行為（來源）
以下為 2026-12-05 自官方文件讀取之逐字語意，來源：

- `https://code.claude.com/docs/en/plugins/org`（Manage Claude Code plugins for your organization；2026-12-05 讀取）
- `https://code.claude.com/docs/en/github-enterprise-server.md`（GHES 市集白名單範例；2026-12-05 讀取）
- `https://code.claude.com/docs/en/settings.md`（settings index：`strictKnownMarketplaces`（Managed；Allowlist the marketplace sources users can add and install from）、`extraKnownMarketplaces`（Any file；Register marketplaces for a repository or an organization）、`blockedMarketplaces`、`pluginSuggestionMarketplaces`、`disableCommandPluginSources`、`allowedChannelPlugins`（皆 Managed）；2026-12-05 讀取）

逐字／語意重點：

- 「Managed settings let you decide which plugins Claude Code installs and allows on every machine in your organization. Users can't override them.」
- `extraKnownMarketplaces`：以市集自身的 `marketplace.json` `name` 為鍵，一併宣告 `source` 物件與（可選）`autoUpdate`；受管條目會取代低優先序的同名條目且不合併；對官方市集 `claude-plugins-official` 而言，`enabledPlugins` 內已有 `<name>@claude-plugins-official: true` 即視為已宣告，否則需明示 `extraKnownMarketplaces` 條目（非互動 `-p`／CI 中不會自動註冊）。ommd 無 claude.ai 整合：`claude-plugins-official` 不享有任何同步豁免，一律以一般 managed policy 管道處理（PM 裁決 SA-164，OQ-1）。
- `enabledPlugins` 受管為 `true` → 強制啟用、使用者 disable 無效；受管為 `false` → 所有 scope 封鎖並自市集列表隱藏。
- `strictKnownMarketplaces`（別名 `allowedMarketplaces`）：「Allowlist of marketplace sources. `[]` blocks every source, including the official marketplace.」條目型別：
  - `{ "source": "github", "repo": "your-org/approved-plugins", "ref"?: …, "path"?: … }`
  - `{ "source": "github", "repo": "your-org/*" }`：owner wildcard；`*` 必須代表完整 repo 名稱；`*/plugins`、`your-org/tools-*` 視為無效、永不比對；需 v2.1.223+。
  - `{ "source": "git", "url": "https://gitlab.example.com/tools/plugins.git", "ref"?: …, "path"?: … }`
  - `{ "source": "url", "url": "https://plugins.example.com/marketplace.json" }`（僅比對 `url`；`headers` 不參與）
  - `{ "source": "file" | "directory", "path": "/opt/..." }`（絕對路徑）
  - `{ "source": "hostPattern", "hostPattern": "^github\\.example\\.com$" }`：以 regex 比對 `github`／`git`／`url` 來源之 host；pattern 可出現在 host 任意位置，故須以 `^…$` 錨定；比對按 regex 原樣（區分大小寫；需不分大小寫時由宣告者自行加 `(?i)`——PM 裁決 SA-164，OQ-7）；`github` 來源恆以 `github.com` 參與比對；GHES／GitLab 私有主機的典型用法。
  - `{ "source": "pathPattern", "pathPattern": "^/opt/approved/" }`：regex 比對 `file`／`directory` 之 `path`；`".*"` 允許全部本機路徑。
  - `{ "source": "skills-dir" }`：不比對任何市集；僅用於允許 skills 目錄外掛（見 FR-164-09）。
- `blockedMarketplaces`：與 allowlist 相同的 source 物件；**先於 allowlist 檢查**，兩清單皆命中即封鎖。比對比 allowlist 寬鬆：git URL 正規化（`git@`↔`https://`、`.git` 後綴、結尾斜線）；`github` 條目同時阻擋等效 `git` URL（反之亦然）；`owner/*` 之 owner 比對不分大小寫；無 `ref`／`path` 之條目阻擋該 repo 的所有 ref／path；`url` 條目亦適用於使用者直接以 `https://` repo URL 新增（v2.1.232+，忽略 `.git` 後綴與 `#ref`）。`{ "source": "skills-dir" }` 阻擋 skills 目錄外掛；僅含 `skills-dir` 之 blocklist 不構成「有效限制」（不阻擋無法辨識來源之外掛）。
- 比對語意（allowlist）：`url` 僅比對 `url`；`github`／`git` 之 `repo`／`url`、`ref`、`path` 三者皆須全等（或雙方皆缺）；entry 無 `ref` 不涵蓋帶 `ref: "main"` 的 source；`github` 與 `git` 條目不互相通用；trailing slash、`.git` 後綴、`ssh://` vs `https://` 視為不同值；owner wildcard 之 `ref`／`path` 規則同上，`path` 省略時匹配 repo 內任意 path；wildcard 比對區分大小寫。
- 檢查時機：(a) 使用者新增市集時；(b) 每次 install／update／refresh／auto-update 之前；(c) session 啟動時對已安裝外掛重新檢查——來源不再符合者不載入。`/plugin` 以 `Marketplace "<name>" is not in the allowed marketplace list` 或 `Marketplace "<name>" is blocked by enterprise policy` 顯示政策錯誤。
- 允許清單非空（或 blocklist 含非 `skills-dir` 條目）時，來源無法辨識之已安裝外掛不得載入，且顯示政策錯誤而非 not-found。
- skills-directory 外掛（`~/.claude/skills/`、專案 `.claude/skills/` 中含 `.claude-plugin/plugin.json` 之目錄）：allowlist 存在且無 `skills-dir` 條目 → 停止載入；無 manifest 的 plain skills 不受影響。
- `disableSideloadFlags`：拒絕 `--plugin-dir`、`--plugin-url`、`--agents`、Agent SDK `plugins` 選項、`CLAUDE_CODE_PLUGIN_DIRS` 環境變數；`--mcp-config` 亦拒絕（除非其中所有 server 皆為 in-process `type: "sdk"`）；拒絕 SDK 執行期 `addPlugins` 注入。`/plugin` 介面無對應開關。
- `disableCommandPluginSources`：阻擋 `command` source（由命令產生 plugin 目錄）外掛的安裝／更新／載入；未設定時繼承 `allowManagedHooksOnly`。
- `pluginSuggestionMarketplaces`：列出可出現為終端機安裝建議的市集；前提為該市集已註冊、且其 source 於同一 managed policy 內宣告（`extraKnownMarketplaces` 或 allowlist entry）；官方市集只需列名。
- `pluginTrustMessage`：附加至 `/plugin` 安裝前信任警告之後（原文不變）。
- `autoUpdate`（受管）：managed 設 `true`／`false` 時，使用者 toggle 被拒絕，錯誤訊息以 `Auto-update for '<name>' is set by` 開頭；managed 未設時使用者 toggle 生效。`DISABLE_AUTOUPDATER`（managed `env` 區塊）可整體關閉外掛 auto-update（並同時關閉 CC 自身更新；`FORCE_AUTOUPDATE_PLUGINS=1` 可僅保留外掛更新）。
- 鍵別名（v2.1.232+）：`allowedMarketplaces` ≡ `strictKnownMarketplaces`、`additionalMarketplaces` ≡ `extraKnownMarketplaces`；同時設定時 canonical 鍵優先；舊版 client 忽略別名。
- `allowManagedPermissionRulesOnly` 免除（CC 行為記錄：宣告於 managed `extraKnownMarketplaces`、或被 `strictKnownMarketplaces` 涵蓋（非 `hostPattern`／`pathPattern` 條目）、或 claude.ai 組織市集之外掛，其 `allowed-tools` 免除 managed-only 規則，v2.1.284+）：**不屬於本 REQ**（PM 裁決 SA-164，OQ-2）；將另立 REQ。在新 REQ 完成前，managed 市集外掛之 `allowed-tools` 依既有 permission 語意（REQ-153 體系）處理，不預設免除。
- GHES 用例（逐字）：`"strictKnownMarketplaces": [{ "source": "hostPattern", "hostPattern": "^github\\.example\\.com$" }]`，說明「use the `hostPattern` source type to allow all marketplaces from your GHES instance without enumerating each repository」。GHES 市集一律以完整 git URL 新增（`owner/repo` 永遠解析為 github.com）；managed settings 註冊者走機器本機 git 憑證，不經 claude.ai。
- 空 allowlist（`[]`）鎖死全部來源（含官方）。本 REQ 明示**不適用 claude.ai 託管面**（server-managed settings、claude.ai 市集同步、`syncClaudeAiPlugins` 等）：ommd 無 claude.ai 帳戶整合、無 server-managed settings 通道，claude-plugins-official 不享有任何同步豁免（PM 裁決 SA-164，OQ-1）。

# ommd 現況（2026-12-05 實測）
- managed settings 基礎層已存在：`crates/oh-my-moda-config/src/settings.rs` 解析 `$OMD_MANAGED_SETTINGS_FILE`，預設 `/etc/oh-my-moda/managed-settings.json`；managed 規則優先、唯讀；解析失敗 fail-closed（`settings.rs:388-389, 421-450, 631-665, 710-723`）。
- `rg -i 'extraKnownMarketplaces|strictKnownMarketplaces|blockedMarketplaces|disableSideloadFlags|disableCommandPluginSources|pluginSuggestionMarketplaces|enabledPlugins' crates/ scripts/` → 零命中（2026-12-05 實測）。
- 外掛命令面（REQ-063）未實作；`/status` 的 Marketplace auto-update 列（REQ-123）已立項未實作；`--plugin-dir`／`--plugin-url`（REQ-044/045）未實作。
- 結論：本 REQ 為全新功能；可重用既有 managed settings 載入／合併／fail-closed 機制，無需另建政策通道。

# 使用者故事
作為組織管理員，我希望在 managed settings 宣告市集允許／封鎖清單與受管市集，使全組織 ommd 一致執行同一政策，防止開發者安裝未審核的外掛、並讓 GHES 上的內部市集以 hostPattern 一次放行；
作為開發者，當我的操作被政策阻擋時，我希望看到明確的錯誤（例如 `blocked by enterprise policy` 並列出允許來源），而不是靜默不載入或誤導的 not-found。

# 功能需求 (FR)

## A. 受管註冊 `extraKnownMarketplaces`
- FR-164-01：managed settings 之 `extraKnownMarketplaces`（canonical；別名 `additionalMarketplaces`）於啟動時逐一註冊（name → `{source, autoUpdate?}`）；managed 條目與低優先序同名條目以 managed 為準，欄位不合併。
- FR-164-02：managed 條目的 `source` 必須先通過 `strictKnownMarketplaces` 檢查；不符者拒絕註冊、記警告，且不得半套用（該條目整體捨棄）。
- FR-164-03：`autoUpdate` 由 managed 鎖定：managed 設 `true`／`false` 時，使用者於 `/plugin` 的 toggle 被拒絕，錯誤訊息以 `Auto-update for '<name>' is set by` 開頭；managed 未設該欄位時，使用者 toggle 持久化生效。`DISABLE_AUTOUPDATER`（managed `env` 區塊）為整體開關，語意同 CC。
- FR-164-04：官方市集 `claude-plugins-official`：managed `enabledPlugins` 含 `<name>@claude-plugins-official: true` 即視為已宣告；否則（含 `-p`／CI）不得自動註冊，除非 `extraKnownMarketplaces` 明示。`claude-plugins-official` 不享有任何 claude.ai 同步豁免——一律以一般 managed policy 管道處理（PM 裁決 SA-164，OQ-1）。

## B. 允許清單 `strictKnownMarketplaces`
- FR-164-05：解析 `strictKnownMarketplaces`（別名 `allowedMarketplaces`）；值為 source 物件陣列；`[]` → 全部來源拒絕（含官方市集）。
- FR-164-06：支援的 source 型別與比對：
  - `github`：`{source, repo, ref?, path?}`；`repo` 全等比對；owner wildcard `owner/*`（`*` 必須為完整 repo 名；`*/x`、`o/pre*` 無效並永不比對；區分大小寫）。
  - `git`：`{source, url, ref?, path?}`；`url` 全等比對。
  - `url`：`{source, url}`；僅比對 `url`，`headers` 不參與。
  - `file`／`directory`：`{source, path}`；`path` 為絕對路徑，全等比對。
  - `hostPattern`：`{source, hostPattern}`；regex 比對 `github`／`git`／`url` 來源之 host；pattern 不自動錨定，`^…$` 由宣告者自行撰寫；比對按 regex 原樣（區分大小寫），需不分大小寫時由宣告者自行加 `(?i)`（PM 裁決 SA-164，OQ-7）；`github` 來源恆以 `github.com` 參與比對（GHES 例：`^github\.example\.com$`）。
  - `pathPattern`：`{source, pathPattern}`；regex 比對 `file`／`directory` 之 `path`；`".*"` 允許全部本機路徑。
  - `skills-dir`：`{source: "skills-dir"}`；不比對任何市集，僅供 FR-164-09 使用。
- FR-164-07：`github`／`git` 比對語意：`repo`／`url`、`ref`、`path` 三者皆須全等或雙方皆缺；entry 無 `ref` 不涵蓋帶 `ref` 的 source；`github` 與 `git` 條目不互相通用；trailing slash、`.git` 後綴、`ssh://` vs `https://` 視為不同值。
- FR-164-08：檢查時機：(a) 新增市集；(b) install／update／refresh／auto-update 之前；(c) session 啟動時對已安裝外掛重新檢查。session 啟動檢查失敗之外掛不載入。
- FR-164-09：allowlist 存在且無 `skills-dir` 條目時，`~/.claude/skills/*/` 與專案 `.claude/skills/*/` 中含 `.claude-plugin/plugin.json` 者不載入；無 manifest 之 plain skills 不受影響。
- FR-164-10（PM 2027-01-01 修訂，照 CC 2.1.358 實測，見 REQ-165）：managed 檔**整檔不是合法 JSON 物件**（含 0 位元組，照 FR-115-13；CC 視為沒有設定，ommd 較嚴，理由安全）→ 啟動中止、非 0 結束、不送模型、不執行 hook。**單一欄位型別錯誤**不中止：鎖定鍵以最嚴格的值生效並警告；`disableAllHooks` 型別錯誤忽略該欄並警告；其他鍵照常生效。清單鍵型別錯誤也不中止（PM 2027-01-01 核准 lead 建議，取代先前所有「型別錯誤仍中止」的例外）：`availableModels` 型別錯誤（含 `null`）當空清單，只剩預設模型（照 CC；「預設模型」定義與只含保留字的清單見 REQ-175）；`deniedModels` 寫成**字串**當單一項目清單，照樣封鎖（比 CC 嚴：CC 會讓封鎖失效）；`blockedMarketplaces` 寫成**單一 source 物件**同樣當單一項目清單（同一理由）；`deniedModels`、`blockedMarketplaces` 的**其他型別（數字、布林、其他物件）中止啟動**（比 CC 嚴：忽略會讓封鎖靜默失效）；`strictKnownMarketplaces` 型別錯誤當空白名單（照 CC）；`extraKnownMarketplaces` 型別錯誤忽略該欄、清單內壞項目（含非法 source／regex）忽略該項，均警告指名鍵（照 CC）；`deniedModels`、`blockedMarketplaces`、`strictKnownMarketplaces` 為 `null` 視為未設。

## C. 封鎖清單 `blockedMarketplaces`
- FR-164-11：`blockedMarketplaces` 先於 allowlist 檢查；兩清單皆命中即封鎖。比對較 allowlist 寬鬆：git URL 正規化（`git@`↔`https://`、`.git` 後綴、結尾斜線）；`github` 條目阻擋等效 `git` URL，反之亦然；`owner/*` 之 owner 比對不分大小寫；無 `ref`／`path` 之條目阻擋該 repo 全部 ref／path；`url` 條目亦適用於使用者直接以 `https://` repo URL 新增之情形（忽略 `.git` 後綴與 `#ref`）。
- FR-164-12：`blockedMarketplaces` 含 `{source: "skills-dir"}` → 停止載入 skills 目錄外掛；僅含 `skills-dir` 之 blocklist 不構成「有效限制」，不觸發 FR-164-13 的 not-found 封鎖。

## D. 來源無法辨識之外掛
- FR-164-13：當 allowlist 非空，或 blocklist 含非 `skills-dir` 條目時，marketplace 來源無法判定之已安裝外掛不得載入；呈現面（`/plugin`、`plugin list`）顯示政策錯誤而非 not-found。

## E. 受管啟用／停用 `enabledPlugins`
- FR-164-14：managed `enabledPlugins["<plugin>@<marketplace>"] = true` → 強制啟用，使用者 `plugin disable` 無效（重啟後仍載入）；`= false` → 所有 scope 封鎖，且該外掛自市集列表隱藏。
- FR-164-15：`enabledPlugins = true` 所依之市集未註冊且不被允許時，該外掛不安裝、不載入。

## F. 旁路旗標與 command source
- FR-164-16：`disableSideloadFlags: true` → 啟動即拒絕 `--plugin-dir`、`--plugin-url`、`--agents`、Agent SDK `plugins` 選項、`CLAUDE_CODE_PLUGIN_DIRS` 所列目錄（拒絕方式：明確錯誤訊息並非零退出）；`--mcp-config` 亦拒絕，除非其中所有 server 皆為 in-process `type: "sdk"`；SDK 執行期 `addPlugins` 一併拒絕。
- FR-164-17：`disableCommandPluginSources: true` → 阻擋 `command` source（由命令產生 plugin 目錄）外掛之安裝／更新／載入；未設定時繼承 `allowManagedHooksOnly` 之值。

## G. 建議與信任文字
- FR-164-18：`pluginSuggestionMarketplaces`：僅列名市集之外掛可作為終端機安裝建議；生效前提——該市集已註冊於機器、且其 source 於同一 managed policy 內宣告（`extraKnownMarketplaces` 或 allowlist entry）；官方市集只需列名。
- FR-164-19：`pluginTrustMessage`：內容附加至 `/plugin` 安裝前信任警告之後，不覆蓋原文；僅 managed 層可設。

## H. 鍵別名與相容
- FR-164-20：`allowedMarketplaces` ≡ `strictKnownMarketplaces`、`additionalMarketplaces` ≡ `extraKnownMarketplaces`；同時設定時 canonical 鍵優先；僅設別名時生效；ommd 對舊鍵不得報錯。
- FR-164-21：政策檢查為純本機計算（字串／regex）；不因政策檢查發出任何網路請求；git clone／fetch 行為本身不變。
- FR-164-22：使用別名鍵時於 debug log 記錄一次（層級 debug，非警告）。

# 非功能需求
- NFR-164-01：政策檢查不得使啟動增加超過 100 ms（基準：100 個已安裝外掛、10 條規則；純 regex／字串比對）。
- NFR-164-02：`hostPattern`／`pathPattern` 之 regex 必須在線性時間引擎或帶逾時機制下評估，防止 ReDoS；非法 regex 的處理依 FR-164-10（忽略該項並警告）。
- NFR-164-03：政策拒絕之錯誤訊息必須包含被拒絕來源之識別（市集名稱＋source 描述）；blocklist 命中時訊息須含 `blocked by enterprise policy` 語意；allowlist 未命中時訊息須列出允許之來源（CC 行為：訊息中附允許清單）。
- NFR-164-04：不得新增任何使用者可寫的等效政策鍵；政策唯一來源為既有 managed settings 層。
- NFR-164-05：所有政策判定結果須可於 `--debug`／debug log 逐筆重現（記錄：外掛、來源、命中的規則、結論），供稽核。

# 驗收條件（可測試）
- AC-164-01：managed 設 `extraKnownMarketplaces.m1 = {source:{source:"git",url:"<本地 bare repo>"}}`；以隔離 `$OMD_MANAGED_SETTINGS_FILE` 啟動 ommd，`ommd plugin marketplace list`（或對應介面）列出 m1，且註冊 clone 使用本機 git 憑證。
- AC-164-02：`strictKnownMarketplaces = [{source:"github",repo:"o/r"}]`；`ommd plugin marketplace add https://github.com/o/r` 成功；add `o/other` → 失敗，stderr 含 allowed marketplaces 清單。
- AC-164-03：`strictKnownMarketplaces = []` → 任意來源（含 `anthropics/claude-plugins-official`）add 皆失敗。
- AC-164-04：同一來源同時列於 allowlist 與 blocklist → 被拒且訊息含 `blocked by enterprise policy`。
- AC-164-05：`hostPattern "^github\\.example\\.com$"`：`https://github.example.com/a/b.git` 通過；`https://github.com/a/b` 被拒（github 來源恆視為 github.com）。
- AC-164-06：`pathPattern "^/opt/approved/"`：`file:///opt/approved/m.json` 通過、`file:///opt/other/m.json` 被拒；`".*"` 全通過。
- AC-164-07：`github` owner wildcard `your-org/*`：`your-org/a` 通過；`your-org/a/b`（repo 名含斜線）與 `other/a` 被拒；`*/plugins`（無效條目）永不比對。
- AC-164-08：allowlist 僅有 `{github, o/r}` 時，`git https://github.com/o/r.git`（git 型）被拒；僅有 `{git, url}` 時，`github o/r` 被拒。
- AC-164-09：entry 無 `ref`、source 帶 `ref:"main"` → 拒；entry 與 source 皆無 `ref` → 通過；entry `ref:"main"`、source 無 `ref` → 拒（雙方皆缺才通過）。
- AC-164-10：已安裝外掛之市集自 allowlist 移除後重啟 → 該外掛不載入；`/plugin`（或 `plugin list`）顯示 `not in the allowed marketplace list`。
- AC-164-11：auto-update 對不符 allowlist 之市集於檢查時被拒（不發出 clone／fetch）。
- AC-164-12：managed `enabledPlugins["p@m"] = false` → 重啟後外掛不載入且不列於市集列表；`= true` 且使用者執行 `plugin disable p` → 重啟後仍載入。
- AC-164-13：managed `autoUpdate=false` → 使用者 toggle 失敗，訊息以 `Auto-update for 'm' is set by` 開頭；managed 未設 → toggle 成功且持久化。
- AC-164-14：allowlist 無 `skills-dir` → `~/.claude/skills/x/.claude-plugin/plugin.json` 存在時不載入，無 manifest 之 plain skill 仍載入；blocklist 含 `skills-dir` 時同效。
- AC-164-15：`disableSideloadFlags=true` → `--plugin-dir ./x` 啟動即失敗且訊息命名 `disableSideloadFlags`；`CLAUDE_CODE_PLUGIN_DIRS=/x` 同；`--mcp-config` 含非 `type:"sdk"` server → 拒絕；全部為 in-process sdk → 通過。
- AC-164-16：`disableCommandPluginSources=true` → command source 市集之 `plugin install` 被拒；未設定且 `allowManagedHooksOnly` 為 false → 允許。
- AC-164-17：同時設 `allowedMarketplaces`（alias）與 `strictKnownMarketplaces` → canonical 生效；僅設 alias → 生效；別名不觸發錯誤。
- AC-164-18：managed settings 含非法 regex（如 `[`）→ 啟動報錯且不套用任何政策（無半套狀態）。
- AC-164-19：managed `extraKnownMarketplaces` 與使用者同名市集設定衝突 → managed 勝出且不合併（使用者端改回後不保留其欄位）。
- AC-164-20：`pluginSuggestionMarketplaces` 未列名之市集市集外掛不出現於安裝建議；列名且 source 已於同一 policy 宣告者可出現。

# 裁決紀錄（2026-12-05，PM 裁決 SA-164）
- OQ-1 — **claude.ai 託管面不適用，整段排除。** ommd 無 claude.ai 帳戶整合、無 server-managed settings 通道、無 `syncClaudeAiPlugins` 路徑。本 REQ 全文不得引用 claude.ai 託管面語意；`claude-plugins-official` 不享有同步豁免——一律以一般 managed policy 管道處理（managed `enabledPlugins` 明示或 `extraKnownMarketplaces` 明示，否則不註冊，含 `-p`／CI）。GHES 之 `hostPattern` 用法保留（GHES 為自建，與 claude.ai 無關）。
- OQ-2 — **`strictPluginOnlyCustomization`／`allowManagedPermissionRulesOnly` 不併入本 REQ，另立 REQ。** 前者影響 skills／agents／hooks／mcp／sideload 面，後者為 permissions 領域與 managed 市集外掛 `allowed-tools` 之交互。由 SA 另立 REQ（Lead 排入下一批 SA 巡檢或直接指派）；本 REQ 僅以交叉引用標註「不在範圍；見另案」（見〈相關但不在本 REQ 範圍〉）。在新 REQ 完成前，managed 市集外掛之 `allowed-tools` 依既有 permission 語意（REQ-153 體系）處理，不預設免除。
- OQ-3 — **`pluginTrustMessage` 留於本 REQ（FR-164-19 不動）。** 該鍵屬 managed policy 語意（僅 managed 層可設），與本 REQ 同源；REQ-138 僅負責 `/plugin` 呈現面。執行面（訊息附加至安裝前信任警告之後、不覆蓋原文）由本 REQ 定義；REQ-138 實作時以引用方式呈現，不重複定義。
- OQ-4 — **`CLAUDE_CODE_PLUGIN_SEED_DIR` 另立 REQ**（容器／CI seed 場景，與本 REQ 執行期政策獨立）；不併入本 REQ，亦不在本 REQ 里程碑內。
- OQ-5 — **維持單一 managed 檔，不實作 `managedSourcesBehavior: "merge"`。** 沿用現況：`$OMD_MANAGED_SETTINGS_FILE` 或 `/etc/oh-my-moda/managed-settings.json`（既有 REQ-011／REQ-118／REQ-163 模式）。多來源合併非目標；若未來由 moda 平台提出具體合併語意（來源優先序、衝突解決、來源追溯），再另案裁決。
- OQ-6 — **僅本 REQ 定義。** FR-164-15 語意（managed `enabledPlugins=true` 而市集未註冊／未被允許 → 不安裝、不載入）為本 REQ 定義之行為；REQ-063 交叉引用留待 REQ-063 下次修訂時補一行，非本 REQ 阻塞項。
- OQ-7 — **按 regex 原樣比對**（CC 文件未明示、DNS 不分大小寫但 regex 預設區分）。不加 case-insensitive 特判；需不分大小寫時由 pattern 自行加 `(?i)`（見 FR-164-06 hostPattern）。
- OQ-8 — **本 REQ 定義語意，REQ-044／REQ-045 僅交叉引用。** `disableSideloadFlags` 波及之 `--mcp-config`、`--agents` 拒絕語意與 help／文件呈現由本 REQ 統一定義（FR-164-16）；REQ-044／REQ-045 實作時僅交叉引用，不重複定義。

登錄：backlog `SA-164`（Source=sa；M3；Priority=Medium；Work Stream=lead；Status=Pending）。與 REQ-063 同批或其後；`disableSideloadFlags`（FR-164-16）可獨立先行。紅線（不得放寬）：FR-164-10 fail-closed、NFR-164-02 ReDoS（線性時間 regex／逾時）、NFR-164-03 錯誤訊息含來源識別（blocklist 命中含 `blocked by enterprise policy`；allowlist 未命中列出允許清單）、NFR-164-04 無使用者可寫等效鍵、FR-164-21 純本機計算、REQ-164 全文不得引用 claude.ai 託管面語意。派工前置：本修訂合入 main。未合入前不得派工實作。

# 依賴
- REQ-063-plugin-command（marketplace／plugin 命令面）
- REQ-044-plugin-dir、REQ-045-plugin-url（`--plugin-dir`／`--plugin-url`；受 FR-164-16 管轄）
- REQ-117-trust-prompt-settings-provenance（managed 來源呈現）、REQ-118-managed-hooks-load-failure-warning（managed 載入失敗警告模式）
- REQ-123-marketplace-auto-update-status（`/status` 呈現面；本 REQ 定義其受管 `autoUpdate` 之執行面）
- REQ-138-plugin-builtin-tab（`/plugin` 呈現面）
- crates/oh-my-moda-config（既有 managed settings 載入／合併／fail-closed 層）

# 相關但不在本 REQ 範圍
- claude.ai 託管面（server-managed settings、claude.ai 市集、`syncClaudeAiPlugins`、claude-plugins-official 之 claude.ai 同步豁免）——明示不適用 ommd（PM 裁決 SA-164，OQ-1）；本 REQ 任何段落不得引用其語意。
- `strictPluginOnlyCustomization`、`allowManagedPermissionRulesOnly` 對 managed 市集外掛 `allowed-tools` 之免除——另立 REQ（PM 裁決 SA-164，OQ-2）；完成前 managed 市集外掛 `allowed-tools` 依 REQ-153 既有 permission 語意處理，不預設免除。
- `CLAUDE_CODE_PLUGIN_SEED_DIR` seed 目錄——另立 REQ（PM 裁決 SA-164，OQ-4）。
- `managedSourcesBehavior: "merge"`（多 managed 來源合併）——不實作；維持單一 managed 檔（PM 裁決 SA-164，OQ-5）；未來由 moda 平台提出具體合併語意時再另案裁決。
- FR-164-15 與 REQ-063 `plugin install` 之交互——僅本 REQ 定義；REQ-063 下次修訂補交叉引用（PM 裁決 SA-164，OQ-6）。
- `--mcp-config`／`--agents` 之檔案／help 呈現——語意由本 REQ FR-164-16 統一定義；REQ-044／REQ-045 僅交叉引用（PM 裁決 SA-164，OQ-8）。
- REQ-161 `allowedChannelPlugins`（channels 的 managed 允許清單）——已由 REQ-161 涵蓋。
- REQ-031（input/output 格式，內容過時）——無關。

# 里程碑（PM 裁決 SA-164）
M3（外掛政策面；backlog `SA-164`，M3／Medium／lead；與 REQ-063 同批或其後）。`disableSideloadFlags`（FR-164-16）可獨立先行，不依賴政策比對引擎。派工前置：本裁決修訂合入 main（Lead 排程）；未合入前不得派工實作。

## CC 2.1.358 實測：市集清單型別錯誤（sa 2027-01-01）

bwrap 內假的 managed 檔，`-p`，`docs/architecture/SA-165/`。型別錯誤一律**不中止啟動**，印「Managed settings contain invalid entries…」。

| 鍵 | 整欄型別錯（字串、數字、布林、物件） | `null` | 清單內壞項目 |
|---|---|---|---|
| `strictKnownMarketplaces` | **空白名單**：任何市集都不准（fail-closed） | 視為未設 | 忽略該項；全部壞 → 空白名單 |
| `blockedMarketplaces` | **整欄丟棄**，不擋任何市集（fail-open） | 視為未設 | 忽略該項 |
| `extraKnownMarketplaces` | 整欄忽略（含 `null`） | 忽略並警告 | 忽略該項 |

判定方式：`plugin marketplace add <本機目錄>` 的成敗。與 FR-164-10「解析失敗整體 fail-closed」及目前暫定的中止啟動不同；是否比 CC 嚴待 pm 裁決。
