# 功能描述
為 ommd 新增 managed settings 鍵 **`allowManagedHooksOnly`**：`true` 時 hooks 執行面收窄到「受管範圍」——僅 managed settings 宣告的 hooks、host／Agent SDK 內嵌之 hooks、以及 managed settings `enabledPlugins` 強制啟用之外掛的 hooks 會執行；user／project／local settings 的 hooks、其他已安裝外掛（含未 force-enable 之外掛）的 hooks 與 mods、skills／commands／agents frontmatter hooks、以及未強制啟用外掛之 monitors 全部停止執行。`statusLine`／`fileSuggestion` 收窄至 managed settings（CC 語意；ommd 現無此二功能，見「相關但不在本 REQ 範圍」）。

本 REQ 為 **SA-165 OQ-4 之落地 REQ**：PM 裁決「`allowManagedHooksOnly` 不併入 REQ-165、本批不立案，列為下一批巡檢候選（與 REQ-166 同批）」。本 REQ 不改 REQ-164／REQ-165 任何語意；frontmatter hooks 的停跑與 REQ-165 FR-165-07（`allowed-tools` 預核准失效）互補而非取代。

# Claude Code 行為（來源）
以下為 2026-12-05 自官方文件讀取之逐字／語意；來源：

- `https://code.claude.com/docs/en/settings-reference.md`（`### allowManagedHooksOnly`、`#### What runs under allowManagedHooksOnly`、`### disableAllHooks` 及其「Status line and file suggestion gates」子節、`### disableCommandPluginSources`；2026-12-05 讀取）
- `https://code.claude.com/docs/en/hooks.md`（「Administrators can use allowManagedHooksOnly…」段落；2026-12-05 讀取）
- `https://code.claude.com/docs/en/org.md` 之 managed settings 控制矩陣（`disableCommandPluginSources` 預設跟隨 `allowManagedHooksOnly`；`allowManagedHooksOnly` 不信任使用者自選 plugins 的 hooks；2026-12-05 讀取）

逐字重點（settings-reference.md）：

`### allowManagedHooksOnly`
- 「**Scope**: Managed」；「**Type**: Boolean」；「**Default**: unset, so hooks from every settings scope and plugin run」
- `true`：「only managed hooks run, plus Agent SDK hooks and hooks from plugins your managed settings force-enable.」
- `false`：「hooks from every settings scope and plugin run」

`#### What runs under allowManagedHooksOnly`（`true` 時）：
- 「**Managed and SDK hooks run**: hooks from managed settings and hooks the Agent SDK registers in process」
- 「**Force-enabled plugin hooks run**: hooks from plugins your managed settings force-enable through `enabledPlugins`. Claude Code matches on the full `plugin@marketplace` ID, so a plugin with the same name from a different marketplace stays blocked.」
- 「A mod in such a plugin loads only when it counts as your organization's」
- 「**Monitors from other plugins are blocked**: a plugin's monitors don't start unless the plugin is force-enabled. Requires Claude Code v2.1.310 or later」
- 「**Everything else is blocked**: user, project, and local hooks, hooks and mods from other installed plugins, and hooks declared in agent frontmatter. Mods built into Claude Code keep running. To block only users' mods, set `allowManagedModsOnly` instead.」
- 「**Command-sourced plugins are disabled**: … including plugins force-enabled in managed `enabledPlugins`, unless you set `disableCommandPluginSources` to `false` explicitly」
- 「**Marketplace `headersHelper` commands are blocked**: … unless `disableCommandPluginSources` is explicitly set to `false`, except for a marketplace that managed settings themselves declare. Requires Claude Code v2.1.238 or later」
- 「**Status line and file suggestion narrow to managed settings**: Claude Code reads `statusLine` and `fileSuggestion` from managed settings only, following the status line and file suggestion gates」
- 「The `/goal` command can't run while this key is set, because it depends on hooks.」

`### disableAllHooks`（互動語意）：
- 「**In managed settings**: Claude Code disables every configured hook, including managed ones, and keeps running the hooks the Agent SDK registers in process」（Agent SDK hooks 在 managed `disableAllHooks: true` 下仍執行需 v2.1.242+）
- 「**In the Agent SDK's `managedSettings` option**: on a machine where an administrator deploys managed settings, Claude Code ignores this key unless the administrator lets an embedding host add policy. … An administrator's managed hooks, force-enabled plugins' hooks, and your SDK hook callbacks keep running. Requires Claude Code v2.1.309 or later.」
- 「**In any other settings file**: Claude Code disables user, project, local, and plugin hooks; managed hooks, Agent SDK hooks, and hooks from plugins force-enabled in managed `enabledPlugins` keep running」

「Status line and file suggestion gates」：
- 完全關閉：managed settings 設 `disableAllHooks`，或資料夾未受信任；
- 收窄至 managed：`allowManagedHooksOnly` 已設、或非 managed 的 `disableAllHooks` 於 precedence 後為 `true`、或 `--safe-mode` 啟動；
- 收窄時：「Claude Code runs a managed value if one is deployed. Otherwise it skips your value without warning: the status line is disabled, and `@` autocomplete falls back to the built-in file suggestion.」

`### disableCommandPluginSources`（繼承關係）：
- 「**Default**: unset, so Claude Code follows `allowManagedHooksOnly`: an organization that restricts hook execution to managed settings gets command sources disabled too. An application that passes `disableAllHooks: true` in the Agent SDK's `managedSettings` option doesn't by itself disable command sources.」（需 v2.1.229+；`headersHelper` 封鎖需 v2.1.238+）

hooks.md（Administrators 段落）：
- 「Your user, project, local, and plugin hooks are blocked. Hooks from plugins force-enabled in managed settings `enabledPlugins` are exempt」
- 「Claude Code also narrows your `statusLine` and `fileSuggestion` settings to managed settings」
- 「Claude Code also disables plugins with a `command` source … unless `disableCommandPluginSources` is explicitly set to `false`」
- 「Hook entries merge across settings levels rather than replacing each other: user, project, and local settings add their own hooks without removing managed ones, and the `disableAllHooks` setting can't disable managed hooks from outside managed settings.」

org.md 控制矩陣（2026-12-05 讀取）：`disableCommandPluginSources`「When unset, it takes the value of `allowManagedHooksOnly`」；`allowManagedHooksOnly`「Restricts which hooks run… Doesn't trust hooks from plugins users enable themselves」。

# ommd 現況（2026-12-05 實測）

- `rg -i 'allowManagedHooksOnly|disableAllHooks|disableCommandPluginSources|disable_all_hooks' crates/` → 零命中（2026-12-05 實測）。ommd 完全無此三鍵。
- managed settings 基礎層已存在：`crates/oh-my-moda-config/src/settings.rs`（`resolve_managed_settings()`：`$OMD_MANAGED_SETTINGS_FILE` 優先、否則 `/etc/oh-my-moda/managed-settings.json`；managed 層先解析、fail-closed：managed 區段無法解析 → 整體啟動失敗；managed 規則排在前面、managed 優先）。REQ-164 FR-164-10（fail-closed）與 FR-164-16（`disableSideloadFlags`）已定義同類 managed 政策鍵，本 REQ 沿用同一路徑。
- hooks 系統已存在：`crates/oh-my-moda-hooks`（`HookSet` 自 `Settings.hooks` 建立，`matching_hooks` 依 event＋tool_name 配對執行；`run_pre_tool_use`／`run_stop`）。但 `Settings` 為**單一合併視角**——hooks 之**來源層級（managed／user／project／local／外掛）未保留**，現行程式碼無法區分要停用的 hook 與要保留的 hook，這是本 REQ 的主要實作面。
- skills frontmatter `hooks:`：`skills.rs` 有 frontmatter 解析，但 hooks 執行僅走 settings.json 路徑；frontmatter hooks 目前不執行（REQ-165 FR-165-07 之前提即如此）——本 REQ 之 frontmatter hooks 條款於 ommd 落地 frontmatter hooks 時生效。
- `enabledPlugins` 受管鎖定：無實作（REQ-164 已記錄；ommd 無外掛管理）。force-enabled 豁免之完整驗收依賴 plugins 落地（REQ-063／REQ-164）；本 REQ 先落地**判定邏輯**（解析 managed `enabledPlugins` → 建構 force-enabled 集合 → hooks 過濾），以單元測試驗證。
- `statusLine`／`fileSuggestion`：ommd 無此二功能（`rg -i 'status_line|statusline|file_suggestion|filesuggestion' crates/` 僅命中 agent 型別列舉，無設施）。CC 之收窄語意記錄於「來源」，不列入本 REQ FR（見「相關但不在本 REQ 範圍」）。
- `/goal`：REQ-091 未實作；本 REQ 僅要求其落地時併入停用條件。
- mods／monitors（plugin 內建之 hooks 載體與背景監控）：ommd 無此機制；外掛管理落地時一併納入（FR-167-07）。
- Agent SDK 內嵌（in-process hooks）：ommd 無 Agent SDK 宿主形態；保留語意於 FR-167-06，落地時再議。

前置 REQ：REQ-164（managed settings fail-closed、政策鍵實作路徑）、REQ-153（跨層 deny 優先求值）、REQ-118（managed hooks 載入失敗警告，呈現面互補）、REQ-165（frontmatter hooks 與 allowed-tools 預核准）、REQ-004／REQ-030（hooks 系統）、REQ-091（/goal）、REQ-063（/plugin 命令面）。

# 使用者故事
作為組織管理員，我希望在 managed settings 宣告 `allowManagedHooksOnly: true`，讓全組織 ommd 只執行受管部署的 hooks（含組織強制啟用之外掛所宣告的 hooks），杜絕開發者以 `~/.claude/settings.json`、專案 `.claude/settings.json` 或自選外掛注入行為改變；作為操作者，我希望 `--debug` 能逐筆看出哪些 hooks 被此政策擋下、哪些照常執行；作為開發者，我希望當我的 managed settings 設了這個鍵時得到明確、可預期的行為，而不是「設定了但靜默失效」。

# 功能需求 (FR)

## A. 解析與範圍
- FR-167-01：僅 managed settings 之 `allowManagedHooksOnly` 生效；user／project／local settings 之同名鍵**忽略**並於 `--debug` 記錄警告（含來源檔案路徑）。型別非 `true`／`false` → 照 REQ-164 FR-164-10／REQ-165（PM 2027-01-01）：啟動照常、警告、視為 `true`（`"false"` 等字串的讀法依 REQ-165 實測表）；managed `disableAllHooks` 型別錯誤忽略該欄並警告；整檔非 JSON 物件才中止。
- FR-167-02：值為 `false` 或未設定 → 現況行為不變（所有 scope 與外掛之 hooks 依一般規則執行）。
- FR-167-03：本鍵為**執行面**政策；不改變 hooks 的宣告解析（仍照常解析、供診斷列出），只決定是否執行。

## B. 執行允許集合（`true` 時）
- FR-167-04：允許集合＝下列之聯集：
  1. **managed settings 宣告的 hooks**（managed 檔內 `hooks` 所列；檔案位置依 REQ-051 FR-051-06，系統檔優先於環境變數）；
  2. **host 內嵌 hooks**：ommd 進程內由 host 直接註冊的 hooks（ommd 現無此形態；若 ommd 未來提供 SDK／嵌入式 host API，依 FR-167-06 處理）；
  3. **managed `enabledPlugins` 強制啟用之外掛的 hooks**——以完整 `plugin@marketplace` 識別符匹配（同名不同市集**不放行**），比對 managed settings 之 `enabledPlugins` 值為 `true` 者之集合；外掛來源含 managed `extraKnownMarketplaces` 宣告之市集。
- FR-167-05：其餘 hooks 全數停止執行：user／project／local settings hooks、未 force-enable 之已安裝外掛之 hooks（含其 mods）、skills／commands／agents frontmatter hooks、未 force-enable 外掛之 monitors（ommd 落地 monitors 時）。
- FR-167-06：host 內嵌 hooks（對應 CC 之 Agent SDK in-process hooks）不在本鍵管轄；host 以何要式嵌入由 host 自身政策決定。ommd 目前無此形態——本 FR 僅固定語意，待嵌入式 host 需求出現時由新 REQ 落地。
- FR-167-07：外掛為 ommd 未實作能力——FR-167-04(3) 與 FR-167-05 中「外掛 hooks／mods／monitors」之完整行為依賴 plugins 落地（REQ-063／REQ-164）。本 REQ 先落地：解析 managed `enabledPlugins` → 建構 force-enabled 集合（純函式，單元可測）；外掛載入時以此集合過濾 hooks。REQ-063 落地前，`enabledPlugins` 強制啟用集合為空，行為等同僅 managed hooks 執行。

## C. 與其他鍵之互動
- FR-167-08（`disableAllHooks`）：
  - managed `disableAllHooks: true` → **所有** settings 來源 hooks 均停（含 managed 與 force-enabled 外掛）；host 內嵌 hooks（FR-167-06）不受影響。
  - 非 managed `disableAllHooks: true` → user／project／local／外掛 hooks 停；managed 與 force-enabled 外掛 hooks **持續執行**。
  -`allowManagedHooksOnly: true` 與非 managed `disableAllHooks: true` 同時存在：後者對前者已排除之集合無額外效果（結果相同），不矛盾。
  - **非 managed 的生效值（PM 補，2026-12-23，D-177；CC 2.1.357 `-p` 實測）：** 不是「任一層為 `true` 就停用」。
    - 依 `--settings`、local、專案、使用者的順序取第一個有設定的值。`--settings` 設 `true` 已實測；設 `false` 時依同一順序，未實測。
    - 專案層只有 `true` 有效；專案層的 `false` 視為未設定，不能重新開啟使用者關掉的 hook。
    - `/goal` 的可用判定（FR-167-10）使用同一個結果。
  - **非 managed 的 `disableAllHooks` 不是布林（含 `null`）時（PM 補，2026-12-23，D-177；比 CC 嚴格，PM 核准，理由安全）：** CC 2.1.357 不採用整個設定檔；ommd 改為只不載入**該檔**宣告的 hooks，該檔的其他設定（如 `permissions`、`env`）照常採用。若該檔同時宣告 PreToolUse hook，則比照 `onFailure` 不合法 **fail-closed**（該事件的工具呼叫擋下並說明設定不合法），不得讓不合法的值使 PreToolUse 靜默不生效而放行。managed 的同鍵非布林仍依 FR-167-01、AC-167-07 由 managed 解析失敗處理。
  - 互動求值順序固定：先判 managed `disableAllHooks`（全停），次判 `allowManagedHooksOnly`（收窄至允許集合），最後套用一般 matcher 配對。
- FR-167-09（`disableCommandPluginSources` 繼承，依賴 REQ-164）：本 REQ **不實作** `disableCommandPluginSources` unset→跟隨 `allowManagedHooksOnly` 之繼承語意；該繼承關係屬 REQ-164 之語意範圍，實作於 REQ-164 之同一改動點（2026-12-05 PM 裁決 OQ-4：避免雙源真理）。若 REQ-164 已出貨且未實作繼承，列為 **REQ-164 之 defect**（由 Lead 評估後請 PM 登錄），不於本 REQ 範圍內重做。本 REQ 僅明示規格意圖：`allowManagedHooksOnly: true` 且 `disableCommandPluginSources` 未設時，command 來源外掛停用（含 managed force-enable 者），其 `headersHelper` 亦封鎖（managed 自身宣告之市集除外）——實作與驗收歸 REQ-164。
- FR-167-10（`/goal`）：ommd 實作 REQ-091 `/goal` 時，須於 `allowManagedHooksOnly: true` 時拒絕啟動並說明原因（依賴 hooks）；本 REQ 對 REQ-091 加此前提，不重複定義 `/goal` 行為。
  - **啟動時固定（PM 補，2026-12-23，D-177）：** `/goal` 的可用判定使用會話**啟動時**固定的 hook 政策（與 hooks 的生效集合同一份，FR-167-08 的互動求值結果），兩者一致；會話中途修改設定檔不即時生效，須重啟 ommd。

## D. 可觀測性與警告
- FR-167-11：`--debug` 輸出須包含：本鍵之生效值與來源檔案；被政策擋下之每一個 hook 的來源層級（user／project／local／plugin／frontmatter）、事件名與 matcher（**不含命令內容**，對齊 REQ-118 FR-118-05 之不洩漏原則）；被允許之 managed hooks 清單。
- FR-167-12：被 `allowManagedHooksOnly` 擋下之 hooks **不產生警告**（政策性停用非載入失敗；REQ-118 之警告僅用於「宣告了但載入失敗」）；僅列入 `--debug`。受管 hooks 載入失敗仍依 REQ-118 警告。

## E. 不新增等效鍵
- FR-167-13：本 REQ 不新增任何使用者可寫的等效政策鍵；政策唯一來源為 managed settings。不提供 CLI 旗標覆寫（對齊 CC：無旗標可開啟被此鍵關閉的 hooks）。

- FR-167-11（狀態列閘門，PM 2027-01-01 補；OQ-3 的前提「ommd 實作 `statusLine`」已成立，D-416）：managed `disableAllHooks: true` → 狀態列命令完全不執行。`allowManagedHooksOnly` 生效、非 managed `disableAllHooks` 合併後為 `true`、或 `--safe-mode` → 只執行 managed 的 `statusLine`；managed 未設則停用且不警告。`fileSuggestion` 若已實作，同樣適用。AC-167-15：上述各情形下，使用者 `statusLine` 命令寫的標記檔不存在；managed `statusLine` 在收窄情形下照常執行。

# 非功能需求
- NFR-167-01：判定邏輯於記憶體內完成，不新增檔案系統 I/O；啟動時間增量 < 10 ms（不含外掛載入）。
- NFR-167-02：被擋下 hooks 之 debug 列舉上限 100 筆／工作階段（超出以計數總結），避免洗版；不含 hook 命令全文（NFR 對齊 REQ-118）。
- NFR-167-03：與 REQ-153 權限求值正交——hooks 過濾不改變工具權限判定；與 REQ-164 政策檢查順序：市集政策（安裝期）先於 hooks 執行期過濾。
- NFR-167-04：`true` 為單調收緊：開啟後不可經 user／project／local settings、`--settings`、環境變數放寬（fail-closed 方向一致）。
- NFR-167-05：無新增網路存取；純本機判定。

# 驗收條件（可測試）
- AC-167-01：managed 設 `allowManagedHooksOnly: true`，user `settings.json` 與 project `.claude/settings.json` 各宣告同一事件之 hook → 兩者皆不執行；managed settings 內宣告之同名 hook 執行；`--debug` 列出被擋之兩筆（含層級與事件名）。
- AC-167-02：managed 設 `false` 或未設 → user／project hooks 照常執行（現況回歸）。
- AC-167-03：user／project／local 設 `allowManagedHooksOnly: true` → 該鍵被忽略、`--debug` 有警告含來源檔案路徑；行為同 AC-167-02。
- AC-167-04：managed `allowManagedHooksOnly: true` ＋ managed `enabledPlugins: {"hello@acme": true}` ＋（測試替身）force-enabled 集合含 `hello@acme` → `hello@acme` 之 hooks 執行；同名不同市集 `hello@evil` 之 hooks 不執行（full `plugin@marketplace` 比對）。（OQ-2 分階段驗收，2026-12-05 PM 裁決）本 AC 以單元測試直接驗證過濾函式；驗收報告須明載分階段事實：哪些 AC 以單元測試驗證、哪些延至 plugins 落地；不得將單元測試通過表述為完整外掛鏈驗收。完整端到端（實際 plugins 載入、monitors、mods）待 REQ-063／REQ-164 plugins 落地後另行驗收。
- AC-167-05：managed `disableAllHooks: true` ＋ `allowManagedHooksOnly: true` → managed hooks 亦不執行。非 managed `disableAllHooks: true` ＋ `allowManagedHooksOnly: true` → managed hooks 仍執行。
- AC-167-06：managed hooks 宣告但腳本不存在 → 啟動不中止；依 REQ-118 產生警告（不被 allowManagedHooksOnly 抑制）；user hooks 不執行且無警告（僅 `--debug` 列舉）。
- AC-167-07（PM 2027-01-01 修訂）：`allowManagedHooksOnly: "yes"`（非布林）→ 啟動照常、警告指名路徑與鍵名、使用者 hook 不執行。另：`ommd doctor` 等啟動時不檢查 hooks 的指令，遇 managed `allowManagedHooksOnly` 非布林只**警告並視為 `true`**（收緊方向，不中止該指令）。
- AC-167-08：skills frontmatter 含 `hooks:`（待 ommd frontmatter hooks 落地後驗收；若落地前即驗收，以單元測試 mock frontmatter hooks 驗證過濾）→ 不執行；未設本鍵時照常執行。
- AC-167-09：`--debug` 輸出中被擋 hooks 列舉不含命令全文（抽查）；列舉超過 100 筆時僅計數。
- AC-167-10：互斥求值真值檢查（單元測試）：`disableAllHooks(managed|non-managed|unset)` × `allowManagedHooksOnly(true|false|unset)` 共 9 組合之執行集合與 FR-167-08 一致。
- AC-167-11：無任何旗標可重新開啟被本鍵關閉之 hooks（`--settings '{"allowManagedHooksOnly": false}'` 不具效力——`--settings` 屬非 managed 層）。
- AC-167-12：若 REQ-091 已落地，`/goal` 於 `allowManagedHooksOnly: true` 時拒絕啟動並顯示原因；否則本 AC 延後至 REQ-091 驗收時一併執行（於 REQ-091 驗收清單登記）。
- AC-167-13（FR-167-08，D-177）：使用者層有一個 PreToolUse hook。`disableAllHooks` 為 `true` 設在使用者、專案、local、`--settings` 各一次 → 都不執行。使用者 `true`＋專案 `false` → 不執行；使用者 `true`＋local `false` → 執行；使用者 `false`＋專案 `true` → 不執行；專案 `true`＋local `false` → 執行；專案 `false`＋local `true` → 不執行。每種情況下 `/goal` 的可用狀態與 hook 一致，managed hook 都執行。
- AC-167-14（FR-167-08 非 managed 非布林，D-177）：使用者層 `settings.json` 同時有一個 PreToolUse hook 與一個其他設定（如 `permissions`），`disableAllHooks` 設為 `"yes"`／`null`（非布林）→ 該檔的 hooks 不載入、該檔的 `permissions` 照常採用；因該檔有 PreToolUse，該事件 **fail-closed**（工具呼叫被擋、說明設定不合法）。對照：同檔沒有 PreToolUse hook → 不 fail-closed，只是該檔 hooks 不載入；managed 同鍵非布林 → 依 AC-167-07 啟動失敗。

# 依賴
- REQ-164-managed-marketplace-policy（managed settings fail-closed 解析 FR-164-10；`enabledPlugins` 受管鎖定；`disableCommandPluginSources`；政策檢查順序）
- REQ-153-permission-model（跨層 deny 優先；求值順序不變）
- REQ-118-managed-hooks-load-failure-warning（呈現面互補；fail-visible 警告分工）
- REQ-165-strict-plugin-only-customization（frontmatter hooks 停跑與 `allowed-tools` 預核准失效；hooks 面鎖定與本鍵為正交開關）
- REQ-004-hooks／REQ-030-hooks（hooks 系統基底）
- REQ-091-goal（`/goal` 停用條件登記）
- REQ-063-plugin-command（plugins 落地；force-enabled 外掛 hooks 的完整驗收依賴）
- crates/oh-my-moda-config（managed settings 解析）、crates/oh-my-moda-hooks（hooks 執行點）、crates/oh-my-moda-agent（skills frontmatter、`--debug` 通道）

# 相關但不在本 REQ 範圍
- `statusLine`／`fileSuggestion` 收窄至 managed settings：ommd 無此二功能（2026-12-05 實測零命中），無 FR 可驗收、無實作面；CC 語意已記錄於「Claude Code 行為」。**OQ-3 裁決（2026-12-05 PM）：不另立 REQ**——不為此單獨立案；待 ommd 立案實作 `statusLine`／`fileSuggestion`（或與 REQ-091 `/goal` 一併）時，於該 REQ 納入收窄語意與 `--safe-mode` 一併處理。`--safe-mode` 同屬該範疇，不在本 REQ。
- mods（plugin 內建 hooks 載體）限制：`allowManagedModsOnly` 為獨立鍵，不在本 REQ；mods 之執行隨 plugins 落地（REQ-063）一併設計。
- plugin monitors 之 force-enable 限制：隨 plugins 落地（REQ-063）一併設計；本 REQ 僅於 FR-167-05 聲明語意。
- Agent SDK in-process hooks：ommd 無此宿主形態（FR-167-06）；若 ommd 未來成為 SDK 宿主，另立 REQ。
- `disableCommandPluginSources` 完整語意與 `headersHelper` 封鎖：屬 REQ-164 範圍；本 REQ 不實作 unset→跟隨 `allowManagedHooksOnly` 之繼承（FR-167-09 依賴 REQ-164 修訂併入；缺則為 REQ-164 defect）。
- `--safe-mode`：不在本 REQ。safe mode 下保留 managed hooks、停用其他 hooks，見 REQ-051 FR-051-02、FR-051-03。
- claude.ai 託管面、Desktop、embedding host 政策注入：ommd 無 claude.ai／Desktop 整合；embedding host 之 host 內嵌 hooks 一律豁免本鍵（FR-167-06，OQ-6 已裁決）；若 ommd 日後成為 SDK 宿主，另立 REQ 定義 host 側政策介面。

# 里程碑
M3（2026-12-05 PM 裁決定案，OQ-5）。與 REQ-164／REQ-165 同批或其後；硬前置＝REQ-164 落地（managed fail-closed 與 managed settings 解析路徑，FR-164-10）；不得插入 M2 進行中佇列（SA-012 → SA-154 → SA-163，D-006 進行中）。與 SA-166（REQ-166 SEED_DIR）同批候選。
分階段驗收（OQ-2）：先落地「解析 managed `enabledPlugins` → force-enabled 集合 → hooks 過濾」之單元可測形式（AC-167-04 以單元測試通過）；完整端到端（實際 plugins 載入、monitors、mods）待 REQ-063／REQ-164 plugins 落地後另行驗收。驗收報告須明載分階段事實（哪些 AC 以單元測試驗證、哪些延至 plugins 落地），不得將單元測試通過表述為完整外掛鏈驗收。

# 裁決紀錄
2026-12-05 PM 裁決（handoff/SA-167-pm-ruling.md；依據 handoff/SA-165-pm-ruling.md OQ-4、handoff/SA-166-pm-ruling.md、AGENTS.md §4.2）：

- OQ-1（fail-closed 對齊）— **同意**：managed settings 解析失敗（含本鍵型別錯誤）沿用 REQ-164 FR-164-10 整體 fail-closed：啟動中止、錯誤指名 managed settings 路徑與鍵名。統一原則：managed 政策鍵解析失敗一律 fail-closed，不另立路徑、不降級為警告。**PM 2027-01-01 修訂（取代本條）：照 CC。整檔非 JSON 物件才中止；`allowManagedHooksOnly` 型別錯誤以 `true` 生效並警告、啟動照常（REQ-164 FR-164-10、REQ-165）。**
- OQ-2（分階段驗收）— **接受**：先落地「解析 managed `enabledPlugins` → force-enabled 集合 → hooks 過濾」之單元可測形式（AC-167-04 以單元測試通過）；完整端到端（實際 plugins 載入、monitors、mods）待 REQ-063／REQ-164 plugins 落地後另行驗收。驗收報告須明載分階段事實（哪些 AC 以單元測試驗證、哪些延至 plugins 落地），不得將單元測試通過表述為完整外掛鏈驗收。
- OQ-3（`statusLine`／`fileSuggestion`）— **不另立 REQ**：ommd 無 `statusLine`／`fileSuggestion` 設施（2026-12-05 實測零命中），無 FR 可驗收、無實作面；CC 語意已保留於「Claude Code 行為」章節。待 ommd 立案實作 `statusLine`／`fileSuggestion`（或與 REQ-091 `/goal` 一併）時，於該 REQ 納入收窄語意與 `--safe-mode` 一併處理；不為此單獨立案。`--safe-mode` 同屬該範疇，不在本 REQ。
- OQ-4（`disableCommandPluginSources` 繼承）— **由 REQ-164 修訂併入**：unset→跟隨 `allowManagedHooksOnly` 之繼承關係屬該鍵之語意範圍，實作於 REQ-164 之同一改動點；本 REQ 不重複實作（避免雙源真理）。若 REQ-164 已出貨且未實作繼承，列為 **REQ-164 之 defect**（由 Lead 評估後請 PM 登錄），不在本 REQ 範圍內重做。FR-167-09 已改寫為依賴 REQ-164。
- OQ-5（里程碑）— **M3**：與 REQ-164／REQ-165 同批或其後（完整 force-enable 驗收依賴 plugins 落地）；不得插入 M2 進行中佇列（SA-012 → SA-154 → SA-163，D-006 進行中）。與 SA-166 同批候選。
- OQ-6（embedding host）— **接受 FR-167-06 語意**：host（Agent SDK 宿主）內嵌之 in-process hooks 一律豁免 `allowManagedHooksOnly`（對齊 CC："Agent SDK hooks run"）。理由：host 為部署方，其政策由 host 自身治理；被嵌入方（ommd 之 settings 政策）不得管轄 host 側執行。若 ommd 日後成為 SDK 宿主，另立 REQ 定義 host 側政策介面；本 REQ 僅固定豁免語意。

紅線（裁決維持不變）：FR-167-13（不新增使用者可寫等效鍵、無 CLI 覆寫旗標）；FR-167-12／NFR-167-02（政策性停用不警告、僅 `--debug` 列舉、不洩漏命令全文、上限 100 筆＋計數總結）；NFR-167-04（單調收緊；不可經 user／project／local／`--settings`／環境變數放寬）；NFR-167-05（無網路存取）；FR-167-09 繼承關係不得在本 REQ 內另實作一份；REQ-164 fail-closed 與 REQ-165 frontmatter hooks 語意不變（正交）。

登錄：SA-167（Source=sa、M3、Medium、Work Stream=lead、Status=Pending；硬前置＝REQ-164 落地）。
前置背景：PM 裁決 SA-165 OQ-4「`allowManagedHooksOnly` 不併入 REQ-165、本批不立案，列入下一批巡檢候選（與 REQ-166 SEED_DIR 同批）」——本 REQ 即該候選之落地，2026-12-05 提出，SA 巡檢批次產出；2026-12-05 經 PM 裁決登錄 backlog 並結案全部 OQ。

# 變更紀錄
- 2026-12-23：依 PM D-177 裁決補：FR-167-08 非 managed `disableAllHooks` 非布林（含 null）的精確語意（只丟該檔 hooks、保留該檔其他設定、該檔有 PreToolUse 則 fail-closed，比 CC 嚴格、PM 核准）；FR-167-10 註記 `/goal` 用啟動時 hook 政策、中途改設定須重啟；AC-167-07 併入 doctor 等非檢查指令對 managed 非布林只警告視為 true；新增 AC-167-14。
- 2026-12-05：依 PM 裁決（handoff/SA-167-pm-ruling.md）——OQ-1～OQ-6 結案改列「裁決紀錄」；FR-167-09 改寫為「依賴 REQ-164 修訂併入（缺則為 REQ-164 defect）」，本 REQ 不實作繼承語意；AC-167-04 與里程碑章節納入 OQ-2 分階段驗收（單元測試先行、完整端到端待 plugins 落地）；OQ-3 明示不另立 REQ 之理由與觸發條件（statusLine／fileSuggestion 立案時一併納入）；里程碑定案 M3；OQ-6 定案 host 內嵌 hooks 一律豁免。不刪除 git 歷史；正文以最新語意為準。
- 2026-12-23：managed 檔位置與 `--safe-mode` 的說明改為引用 REQ-051（D-174）。
