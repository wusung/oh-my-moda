# 功能描述
為 ommd 的 managed settings 層新增兩組 managed-only 政策鍵，對齊 Claude Code（CC）的 plugin-only 客製化封鎖與「僅受管權限規則」語意：

1. `strictPluginOnlyCustomization`：封鎖 user／project 來源的 skills／agents／hooks／MCP servers（可個別選面，或 `true` 全選），並停止 skills-directory 外掛載入。
2. `allowManagedPermissionRulesOnly`：managed settings 成為權限規則（allow／ask／deny）的唯一來源；忽略 user／project／local／`--settings` 的權限規則與 `--allowedTools`；並（自 CC v2.1.282／v2.1.284 起）忽略來自非豁免來源之 skills／commands 的 `allowed-tools` frontmatter。

本 REQ 為 SA-164（OQ-2）之落地 REQ：PM 裁決「`strictPluginOnlyCustomization`／`allowManagedPermissionRulesOnly` 不併入 REQ-164，另立 REQ」。本 REQ 完成前，managed 市集外掛之 `allowed-tools` 依 REQ-153 既有語意，**不預設免除**（PM 裁決 SA-164，重申）。

# Claude Code 行為（來源）
以下為 2026-12-05 自官方文件讀取之逐字／語意；來源：

- `https://code.claude.com/docs/en/settings-reference.md`（設定鍵參考；2026-12-05 讀取）
- `https://code.claude.com/docs/en/plugins/org.md`（plugins org 管理文件，managed-only 規則免除清單；2026-12-05 讀取）
- `https://code.claude.com/docs/en/permissions.md`（managed settings 概述；2026-12-05 讀取）

逐字重點：

`strictPluginOnlyCustomization`：
- 「Block skills, agents, hooks, and MCP servers from user and project sources. Combine it with `strictKnownMarketplaces` to choose which marketplaces users can install plugins from. Add `disableSideloadFlags` to reject the CLI flags that sideload plugins, agents, and MCP servers for a single run.」
- 「**Scope**: Managed。**Type**: `true` to lock all of them, or an array naming the ones to lock, from `"skills"`, `"agents"`, `"hooks"`, and `"mcp"`。**Default**: unset, so nothing is locked」
- 「If you lock any surface, Claude Code also stops loading **skills-directory plugins**, the plugin folders that users keep under `~/.claude/skills/` or `.claude/skills/`. Users place those folders themselves rather than installing them from a marketplace, so Claude Code treats them as user customization under this setting.」
- 「The four sub-key entries below list what else each surface blocks and what still loads. **Claude Code ignores surface names it doesn't recognize rather than failing the settings file, so you can add new surface names before every client has updated.**」
- `.skills`：「Claude Code stops loading skills from `~/.claude/skills/` and `.claude/skills/`, custom commands from `~/.claude/commands/` and `.claude/commands/`, skills and commands under `--add-dir` directories, and skills synced from your claude.ai account. It keeps loading bundled skills, skills in the managed policy directory, and skills from plugins other than skills-directory plugins.」「With the lock on, skills from MCP servers that users, projects, and `--mcp-config` add don't load. Skills from claude.ai connectors still load.」
- `.agents`：「Claude Code stops loading agents from `~/.claude/agents/`, `.claude/agents/`, and `--add-dir` directories. It keeps loading built-in agents, agents in the managed policy directory, and agents from plugins other than skills-directory plugins.」
- `.hooks`：「Stops running: Hooks from user, project, and local `settings.json`；Frontmatter hooks in skills, custom commands, and agents, from the sources that a `skills` or `agents` lock would block。Keeps running: hooks in managed settings, and hooks from plugins other than skills-directory plugins。」「A personal or project skill that declares `hooks` in its frontmatter also loses its `allowed-tools` pre-approval, so your users get permission prompts for the tools that field lists. When such a skill runs in a subagent through `context: fork`, it keeps the pre-approval. A skill that declares no `hooks` keeps its pre-approval too.」「Skills, custom commands, and agents whose frontmatter hooks stop running still load while their own surface isn't locked.」
- `.mcp`：「Claude Code stops loading MCP servers from `~/.claude.json` and `.mcp.json`. It keeps loading `managed-mcp.json` servers, servers from `managedMcpServers`, and MCP servers from plugins other than skills-directory plugins.」

`allowManagedPermissionRulesOnly`：
- 「Make managed settings the only settings source of permission rules. Claude Code then ignores `allow`, `ask`, and `deny` rules in user, project, local, and `--settings` files, ignores `--allowedTools`, hides the always-allow choices in permission prompts, and stops saving new rules.」
- 「When parent settings from an embedding host apply, Claude Code treats them as part of the managed tier. It drops their `allow` rules and `additionalDirectories`, and keeps their `deny` and `ask` rules except `Read` and `Edit` rules whose pattern starts with `!`. A host can't carve paths out of the managed rules with a `!` rule, whether or not you set this key.」
- 「`--disallowedTools` rules and the current session's `deny` and `ask` rules still apply, including after Claude Code reloads settings mid-session. They only restrict, so they can't widen what the managed rules grant. Before v2.1.257, Claude Code dropped those command-line and session rules at the first settings reload.」
- 「When you set this key, Claude Code v2.1.282 or later also ignores the `allowed-tools` frontmatter in skills and `.claude/commands/` files from these sources: A repository's `.claude/` directory；Your `~/.claude/skills/` and `~/.claude/commands/` directories, including skills synced from claude.ai；An `--add-dir` directory；Plugins declared with a `.claude-plugin` manifest inside `~/.claude/skills/` or the project's `.claude/skills/`；Plugins installed from a marketplace or synced from claude.ai, apart from exempt sources（v2.1.284+）；Plugins loaded for one session only, whose ids end in `@inline`, when …（Desktop Code／Cowork session，v2.1.305+）。」
- 「Skills from managed settings and bundled skills keep their `allowed-tools`. `@inline` plugins outside those Desktop sessions keep theirs too, except one named `anthropic-skills`. A skill's `disallowed-tools` still applies.」
- 「This key doesn't lock down the MCP server allowlist; for that, set `allowManagedMcpServersOnly`.」

豁免來源（`allowManagedPermissionRulesOnly` 不影響之市集外掛 `allowed-tools`；plugins/org.md，2026-12-05 讀取）：
- 「Marketplaces in your managed settings: declared in `extraKnownMarketplaces`, or matched by a `strictKnownMarketplaces` entry other than a `hostPattern` or `pathPattern` entry. Entries an embedding host supplies as parent settings don't count」
- 「Your organization's claude.ai marketplaces … It counts when the developer is signed in to that organization, with or without an `extraKnownMarketplaces` entry. A marketplace of a member's own uploads doesn't count」（ommd 無 claude.ai 整合，本條對 ommd 不適用）
- 「Anthropic: built-in plugins, and an official marketplace registered from Anthropic's GitHub organization with no `ref` or `path` field. In cloud sessions, synced plugins that claude.ai marks as official count too」（CC 原文；PM 裁決 SA-165 OQ-2：ommd 不採用本豁免——無官方市集概念，見 FR-165-12 與裁決紀錄）
- 「Session-only plugins (e.g. `--plugin-dir`) … apart from the Claude Desktop and `anthropic-skills` cases」（ommd 無 Desktop 宿主路徑，本條部分不適用；`--plugin-dir` 受 FR-164-16 `disableSideloadFlags` 管轄）

# ommd 現況（2026-12-05 實測）
- managed settings 基礎層已存在（`crates/oh-my-moda-config/src/settings.rs`；`$OMD_MANAGED_SETTINGS_FILE` 或 `/etc/oh-my-moda/managed-settings.json`；fail-closed）——見 REQ-164 現況章節。
- `rg -i 'strictPluginOnlyCustomization|allowManagedPermissionRulesOnly|allowManagedHooksOnly|allowManagedMcpServersOnly' crates/ scripts/` → 零命中（2026-12-05 實測）。
- skills／agents／hooks／MCP 載入路徑存在（`crates/oh-my-moda-agent/src/skills.rs`、`crates/oh-my-moda-agent/src/plugin.rs`、`slash_commands.rs`），但無任何 surface 封鎖機制、無 `allowed-tools` frontmatter 處理（`rg -i 'allowed.tools|allowedTools' crates/` → 零命中）。
- 前置 REQ：REQ-153（權限模型；managed 規則合併語意 FR-153-10）、REQ-164（市集政策；exemption 判定依賴其 `extraKnownMarketplaces`／`strictKnownMarketplaces`）、REQ-118（managed hooks 載入失敗警告）、REQ-116（規則驗證）、REQ-070（allowed-tools 工具白名單）。結論：全新政策面，可複用既有 managed settings 載入／fail-closed 機制。
- ommd 無 claude.ai 帳戶整合、無 Desktop 宿主、無 embedding parent settings 通道（FR-165-10 文件化規格、本期不實作，見裁決紀錄 OQ-3）；claude.ai 同步 skills／市集、claude.ai connector skills、Desktop `@inline` session 豁免皆不適用。

# 使用者故事
作為組織管理員，我希望在 managed settings 宣告 `strictPluginOnlyCustomization`，使全組織 ommd 只載入受管／受信來源的 skills、agents、hooks、MCP，杜絕開發者從 `~/.claude` 或專案目錄塞入未審核的行為改變來源；
作為組織管理員，我希望宣告 `allowManagedPermissionRulesOnly` 後，權限規則只有 managed settings 說了算，使用者與專案的 allow/ask/deny 規則不再生效，且非豁免來源的外掛 `allowed-tools` 不再預先核准工具；
作為開發者，當我的使用者層 skill 因政策不載入時，我希望看到明確的來源識別與原因，而非靜默消失。

# 功能需求 (FR)

## A. `strictPluginOnlyCustomization` 解析與語意
- FR-165-01：解析 managed settings 之 `strictPluginOnlyCustomization`：`true` → 鎖定四個 surface（skills、agents、hooks、mcp）；陣列 → 僅鎖列出的 surface；未設定 → 不鎖。陣列中不識別的 surface 名稱**忽略不報錯**（對齊 CC：前向相容）。型別非法（非布林、非陣列、非 `null`）→ 啟動不中止，視為 `true` 並印警告；`"true"` 視為 `true`；`false`、`null`、`[]` 不鎖；陣列中非字串元素比照不認得的名稱（CC 實測）。
- FR-165-02（skills 面）：鎖定時，停止載入 `~/.claude/skills/`、專案 `.claude/skills/`、`~/.claude/commands/`、專案 `.claude/commands/`、`--add-dir` 目錄下的 skills 與自訂命令。保留：bundled skills、managed policy 目錄下的 skills、非 skills-directory 的外掛 skills。ommd 無 claude.ai 同步 skills，該路徑不適用（不載入即不存在）。
- FR-165-03（agents 面）：鎖定時，停止載入 `~/.claude/agents/`、專案 `.claude/agents/`、`--add-dir` 目錄下的 agents。保留：內建 agents、managed policy 目錄 agents、非 skills-directory 外掛 agents。
- FR-165-04（hooks 面）：鎖定時，(a) 停止執行 user／project／local settings 之 hooks；(b) 停止執行來自「會被 skills／agents 鎖阻擋之來源」的 skills／自訂命令／agents 之 frontmatter hooks；(c) 保留 managed settings hooks 與非 skills-directory 外掛之 hooks。skills（或其 fact：無 frontmatter hooks）仍載入——僅其 hooks 不執行（對齊 CC「frontmatter hooks stop running but the skill still loads」）。
- FR-165-05（mcp 面）：鎖定時，停止載入 `~/.claude.json` 與 `.mcp.json` 宣告的 MCP servers。保留：`managed-mcp.json`／`managedMcpServers` 宣告之 servers、非 skills-directory 外掛之 MCP servers。註：`allowManagedMcpServersOnly`（managed MCP allowlist 唯一來源）不屬本 REQ，見〈相關但不在本 REQ 範圍〉。
- FR-165-06（skills-directory 外掛）：任何一個 surface 被鎖（`skills`／`agents`／`hooks`／`mcp` 任一）即停止載入 skills-directory 外掛（`~/.claude/skills/*/` 與專案 `.claude/skills/*/` 中含 `.claude-plugin/plugin.json` 者）；無 manifest 之 plain skills 不受本條影響（但受 FR-165-02 skills 鎖管轄）。與 REQ-164 `strictKnownMarketplaces`／`blockedMarketplaces` 之 `skills-dir` 語意一致：managed 政策下二者皆停載。
- FR-165-07（frontmatter `allowed-tools` 降級）：hooks 面鎖定時，frontmatter 宣告 `hooks` 之 skills／自訂命令／agents，其 `allowed-tools` 預核准**失效**（該工具呼叫回到一般權限流程）；無 `hooks` frontmatter 者維持預核准；於 `context: fork` 子代理內執行且 hooks 已停跑者，維持預核准（對齊 CC 語意）。
- FR-165-08（純本機計算）：政策判定為純本機字串／路徑比對；不發出任何網路請求。

## B. `allowManagedPermissionRulesOnly` 語意
- FR-165-09：managed 設 `allowManagedPermissionRulesOnly: true` 時，ommd 忽略 user／project／local／`--settings` 檔之 `permissions.allow`、`permissions.ask`、`permissions.deny` 規則，並忽略 `--allowedTools`；permission prompt 不再顯示 always-allow 選項，且不再儲存新規則。managed 規則、`--disallowedTools`、當前 session 的 deny／ask 規則照常生效（含 session 中途 reload 之後）。
- FR-165-10（embedding host，**文件化規格、本期不實作、不列入 AC**；PM 裁決 SA-165 OQ-3）：若 ommd 由 embedding host（Agent SDK `managedSettings`）帶入 parent settings，視同 managed 層：其 `allow` 規則與 `additionalDirectories` 丟棄、`deny`／`ask` 保留（`Read`／`Edit` 且 pattern 以 `!` 開頭者除外）。ommd 獨立 CLI 無此通路，本期不實作、不驗收；規格保留，待 moda 平台提出 SDK 嵌入需求時另案裁決（連同實作與驗收）。
- FR-165-11（`allowed-tools` frontmatter）：設此 key 時，ommd 忽略下列來源之 skills／commands 之 `allowed-tools` frontmatter：(a) 專案 `.claude/`；(b) `~/.claude/skills/`、`~/.claude/commands/`；(c) `--add-dir` 目錄；(d) skills-directory 外掛（含 `.claude-plugin/plugin.json` 者）；(e) 市集安裝／同步之外掛，**除豁免來源**（FR-165-12）。ommd 無 claude.ai，「synced from claude.ai」與 Desktop `@inline` session 分支不適用——文件明示。
- FR-165-12（豁免來源）：下列市集外掛之 `allowed-tools` 不受 FR-165-11(e) 影響：
  a. 於 managed `extraKnownMarketplaces` 宣告之市集，或被 `strictKnownMarketplaces` 匹配之市集——但 `hostPattern`／`pathPattern` 條目**不**構成豁免（比對範圍過寬）；
  c. embedding host parent settings 提供之條目**不**構成豁免。
  （原 (b)「Anthropic 官方市集豁免」依 PM 裁決 SA-165 OQ-2 刪除：ommd 無官方市集概念；`claude-plugins-official` 在 ommd 不享任何豁免（SA-164 OQ-1）；未來 moda 平台建立官方市集機制再另案裁決。）
  豁免僅及 `allowed-tools`；外掛其餘行為仍受 REQ-164 政策約束。`disallowed-tools` frontmatter 一律生效，不受本 FR 影響。managed settings 與 bundled skills 之 `allowed-tools` 一律保留。skills-directory 外掛不在豁免之列（FR-165-11(d)）。
- FR-165-13（與 REQ-153 介接）：本 REQ 實作前，managed 市集外掛 `allowed-tools` 依 REQ-153 既有語意（不預設免除）；本 REQ 實作後，依 FR-165-11/12 判定。deny→ask→allow 求值順序、跨層 deny 優先（REQ-153 FR-153-04/10）不變；本 REQ 只縮小「非豁免來源之 allow」生效範圍，不改變求值順序。
- FR-165-14（MCP 邊界）：本 REQ 不設 MCP allowlist；managed MCP 白名單為 `allowManagedMcpServersOnly` 之範圍（另立或既有 REQ 決定，見〈相關但不在本 REQ 範圍〉）。
- FR-165-15（呈現）：`--debug`／debug log 記錄每次規則來源忽略事件（層級 debug）：檔案、規則、因何 key 而被忽略。permission prompt 於本 key 生效時不顯示 always-allow 選項。

## C. 共通
- FR-165-16：兩鍵皆僅於 managed settings 層生效；出現於 user／project／local 層時忽略該鍵（不報錯、不套用），並於 debug log 註記。
- FR-165-17：政策判定結果須可於 `--debug` 逐筆重現（外掛／skill／規則、來源、命中的鍵、結論），供稽核。

# 非功能需求
- NFR-165-01：政策檢查不得使啟動增加超過 100 ms（基準：100 個已安裝外掛、100 個 skills、10 條規則）。
- NFR-165-02：所有正則（如 FR-165-12 來源比對）須線性時間或帶逾時；非法 pattern 依 REQ-164 FR-164-10 fail-closed。
- NFR-165-03：鎖定導致的停載必須可觀測：stderr 或 `--debug` 須指明被擋者與所屬來源與所屬 key（對齊 REQ-118 之 managed 失敗警示模式）。
- NFR-165-04：不新增任何使用者可寫的等效政策鍵；政策唯一來源為既有 managed settings 層。
- NFR-165-05：解析失敗不得半套用：managed settings 整體 fail-closed（沿用 REQ-164 FR-164-10）。

# 驗收條件（可測試）
- AC-165-01：managed `strictPluginOnlyCustomization: true` → user `~/.claude/skills/x/SKILL.md`、專案 `.claude/agents/y.md`、user settings hook、`~/.claude.json` MCP server 全部不載入；managed settings 宣告之 hook／`managed-mcp.json` server 正常載入。
- AC-165-02：`strictPluginOnlyCustomization: ["skills","hooks"]` → skills 與 hooks 被鎖；agents 與 MCP servers 正常載入。
- AC-165-03：陣列含未知 surface（如 `"widgets"`）→ 不報錯；可識別的 surface 照常鎖定。
- AC-165-04：hooks 鎖定下，frontmatter 含 `hooks:` 之 user skill 仍載入，但其 hook 不執行、其 `allowed-tools` 不預核准（工具呼叫走一般權限流程）；同一 skill 以 `context: fork` 執行時 `allowed-tools` 預核准保留；無 frontmatter hooks 之 user skill 保持預核准。
- AC-165-05：任何 surface 鎖定時，`~/.claude/skills/p/.claude-plugin/plugin.json` 存在之外掛不載入；無 manifest 之 plain skill 在未鎖 skills 時仍載入。
- AC-165-06：agents 鎖定下，`~/.claude/agents/a.md` 不載入；bundled agent 與 managed policy 目錄 agents 正常。
- AC-165-07：mcp 鎖定下，`~/.claude.json` 與 `.mcp.json` 的 server 不連線；managed MCP 正常。
- AC-165-08：`allowManagedPermissionRulesOnly: true` → user settings `permissions.deny: Bash(rm *)` 被忽略（managed 無 deny 時 `rm -rf x` 不被該規則擋）；managed deny 仍生效；`--disallowedTools` 仍生效；session `deny` 仍生效。
- AC-165-09：同上設定 → permission prompt 無 always-allow 選項；接受的新規則不寫入任何 settings 檔。
- AC-165-10：同上設定 → user skill 之 `allowed-tools` 被忽略（工具先走一般權限流程）；`disallowed-tools` 仍生效。
- AC-165-11：managed `extraKnownMarketplaces` 宣告之市集外掛，其 `allowed-tools` 生效；僅被 `strictKnownMarketplaces` 中 `hostPattern` 條目匹配之市集外掛，`allowed-tools` 被忽略。
- AC-165-12：managed 未設兩鍵時，行為與現況一致（user／project 規則照常生效；skills-dir 外掛照常載入）。
- AC-165-13：兩鍵出現於 user settings → 不生效且 debug log 有註記。
- AC-165-14：managed 的 `strictPluginOnlyCustomization: "yes"` → 會話照常啟動、stderr 警告、四個 surface 全鎖（user hook 與 user MCP 伺服器不啟動）、同檔的 deny 仍生效；對照 `false` → 兩者照常。整檔非 JSON 物件 → 啟動失敗、exit 1、零模型請求。
- AC-165-15：`--debug` 可逐筆重現被鎖定的 skills／agents／hooks／MCP 與被忽略的規則來源。

# 依賴
- REQ-164-managed-marketplace-policy（`extraKnownMarketplaces`／`strictKnownMarketplaces` 語意與 FR-164-10 fail-closed 模式；豁免判定依賴之）
- REQ-153-permission-model（FR-153-04/10 求值順序與跨層 deny 優先；FR-165-13 介接）
- REQ-116-permissions-rule-validation、REQ-070-allowed-tools、REQ-118-managed-hooks-load-failure-warning、REQ-002-permission-mode
- crates/oh-my-moda-config（managed settings 載入／fail-closed）、crates/oh-my-moda-agent（skills／hooks／permissions 載入路徑）

# 相關但不在本 REQ 範圍
- `allowManagedHooksOnly`：hooks 執行面的 managed 限定（與 REQ-118 呈現面互補；與 REQ-164 `disableCommandPluginSources` 之繼承關係）。PM 裁決 SA-165 OQ-4：不併入本 REQ、本批不立案；列為下一批巡檢候選 REQ（與 REQ-166 SEED_DIR 同批），承接 user/project settings hooks 全域停用之獨立語意。
- `allowManagedMcpServersOnly`：managed MCP allowlist 唯一來源；`managed-mcp.json`／`managedMcpServers` 之載入語意。不在本 REQ。
- claude.ai 相關豁免與語意（synced skills、claude.ai 組織市集、Desktop `@inline` session）：ommd 無 claude.ai 整合，明示不適用。
- `managedSourcesBehavior: "merge"`：REQ-164 OQ-5 已裁決不實作。
- REQ-153 之求值順序與模式矩陣不變；本 REQ 不改動模式語意。

# 裁決紀錄（2026-12-05，PM 裁決 SA-165；取代原「開放問題」章節）
- 背景：SA-164 OQ-2 裁決「`strictPluginOnlyCustomization`／`allowManagedPermissionRulesOnly` 不併入 REQ-164，另立 REQ，由 SA 於下一批 SA 巡檢批次提出」；本 REQ 即該另立項（2026-12-05 提出）。PM 已登錄 backlog：SA-165（Source=sa、M3、Medium、Work Stream=lead、Status=Pending）；依賴 REQ-164（FR-164-10 fail-closed 模式、FR-164-16；豁免判定依賴 `extraKnownMarketplaces`／`strictKnownMarketplaces` 語意）。
- OQ-1（fail-closed vs 降級該鍵）：採 fail-closed，維持 FR-165-01／NFR-165-05 現狀；理由——managed-only 政策鍵 fail-open 使保證形同虛設，與 REQ-164 FR-164-10、REQ-153 FR-153-12 同旨；warnings-then-continue 不被接受。
- OQ-2（官方市集豁免）：刪除 FR-165-12(b)。ommd 無官方市集概念（moda 平台非 Anthropic 市集；`claude-plugins-official` 在 ommd 不享任何豁免，見 SA-164 OQ-1）；「managed 層註冊、無 `ref`／`path`」並非 ommd 可辨識的優待通道。`allowed-tools` 豁免僅保留 (a)（managed `extraKnownMarketplaces` 宣告，或 `strictKnownMarketplaces` 非 `hostPattern`／`pathPattern` 條目匹配）與 (c)（embedding host parent settings 不構成豁免）。未來若 moda 平台建立官方市集機制，再另案裁決。
- OQ-3（embedding host／Agent SDK `managedSettings` parent settings）：FR-165-10 本期僅文件化、不實作、不列入 AC；ommd 獨立 CLI 無此通路、無法黑箱驗收；規格保留，待 moda 平台提出 SDK 嵌入需求時另案裁決（連同實作與驗收）。本 REQ 無任何 AC 涵蓋 FR-165-10；驗收以「文件存在且標註未實作」為準。
- OQ-4（`allowManagedHooksOnly`）：不併入本 REQ、本批不立案；列為 SA 下一批巡檢候選 REQ（與 REQ-166 `CLAUDE_CODE_PLUGIN_SEED_DIR` 同批）；本 REQ 的 hooks 面鎖定（FR-165-04）與 frontmatter hooks 降級（FR-165-07）已涵蓋部分缺口，殘餘缺口（user/project settings hooks 全域停用的獨立語意）由該 REQ 承接。
- 紅線（不變）：FR-164 紅線全面沿用——fail-closed（NFR-165-05）、ReDoS（NFR-165-02）、錯誤訊息含來源識別（NFR-165-03）、純本機計算（FR-165-08）、無使用者可寫等效政策鍵（NFR-165-04）；REQ-153 求值順序與跨層 deny 優先不變（FR-165-13）。claude.ai／Desktop `@inline`／同步 skills 語意不適用。

# 里程碑
M3（PM 裁決 SA-165：backlog SA-165，M3／Medium／lead／Pending；與 REQ-164 同批或其後；依賴 REQ-164）。派工前置：(1) 本修訂合入 main（已完成）；(2) Lead 排程，且 REQ-164 先行或同批。SA-164 OQ-2 之「REQ-153 語意至本 REQ 完成前不變」續適用。

# CC 2.1.358 實測：managed 值型別錯誤（sa 2027-01-01，`docs/architecture/SA-165/`）

bwrap 內以 tmpfs 蓋 `/etc`，寫假的 `/etc/claude-code/managed-settings.json`；未碰本機 managed 設定。`-p`，每例同檔含 `permissions.deny`。

| 鍵 | 型別錯誤時 |
|---|---|
| `allowManagedPermissionRulesOnly`、`allowManagedHooksOnly`、`allowManagedMcpServersOnly`、`disableSkillShellExecution` | `"true"` → 讀作 `true`；`"yes"`、`1`、`0`、`[]`、`{}` → 視為 `true`（最嚴格值）；`null` → 視為未設 |
| `strictPluginOnlyCustomization` | `"true"`、`"yes"`、`1`、`0`、`{}`、`"hooks"`（字串）→ 視為 `true`；`null`、`[]`、`false` → 不鎖；`["nosuch"]` → 警告、不鎖；`["hooks",5]` → 只鎖 hooks |
| `permissions.disableBypassPermissionsMode` | 非 `"disable"`（含 `true`）→ 視為 `"disable"` |
| `permissions.deny` 寫成字串 | 該欄忽略（deny 不生效），其他鍵照常 |
| `disableAllHooks` | 任何非布林（含 `"true"`）→ 「Failed schema validation. This field was ignored.」**不**套最嚴格值 |
| 整檔非 JSON 物件 | exit 1「none of its settings are in effect」，零模型請求 |

- 所有欄位層級錯誤都印「Managed settings contain invalid entries (remaining valid policies are still enforced)」，會話照常。
- `allowManagedMcpServersOnly`、`disableSkillShellExecution` 只確認警告文字，未驗證實際鎖定效果。
- 影響 REQ-164 FR-164-10：「整體解析失敗 fail-closed」只適用整檔損壞，不適用單一欄位型別錯誤（待 pm 同步）。
- 未測：互動模式是否另有確認框、`managed-settings.d/`、遠端 managed 設定。

