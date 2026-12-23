# 功能說明

Claude Code 提供兩個 settings 鍵，讓管理方（managed settings）鎖定「自我核准型」權限模式，任何人無法單方面放開：

1. `permissions.disableBypassPermissionsMode`：設為字串 `"disable"` 時，沒有人可以進入 `bypassPermissions` 模式（模式閘門）。以 `--dangerously-skip-permissions` 啟動的 session 會改以其他模式開啟；agent 定義裡的 `permissionMode: bypassPermissions` 亦被忽略（v2.1.223 起）。
2. `disableAutoMode`（top-level；亦接受 `permissions.disableAutoMode`）：設為字串 `"disable"` 時，auto mode 從 Shift+Tab 循環中移除；任何原本會以 auto 啟動的 session（`--permission-mode auto`、settings 檔、或內建預設）改以 default 啟動。

這兩個鍵是 managed-settings 鎖（管理方單方面生效、不可被較低層解除），屬於 settings precedence 中的「Locks」類別（strictest wins），典型用途是組織政策：禁止開發機上用全放行模式跑 agent。

ommd 現況（2026-12-05 實測）：
- ommd 的權限模式只由 `permissions.mode` 一個 settings 鍵決定，列舉值為 `Manual`／`Plan`／`Accept`／`AcceptEdits`／`Auto`／`BypassPermissions`／`DontAsk`（`PermissionMode`，serde 預設變體名、大小寫敏感；`crates/oh-my-moda-config/src/settings.rs:276`）。
- `Auto` 與 `BypassPermissions` 在決策矩陣中皆為**無條件 Allow**（`crates/oh-my-moda-config/src/permission.rs:413-417`），且 ommd 無 auto mode 分類器（ommd 文件自述「ommd auto != CC auto；ommd 無安全網」）。
- 無 `--dangerously-skip-permissions`、無 `--permission-mode` CLI 旗標、無 `permissions.defaultMode`、無 `disableAutoMode`／`disableBypassPermissionsMode`（grep 全 crate 零命中；BOOT-3-redo 已記錄 `defaultMode` 不被識別）。
- `--permission-prompts auto`（或 `permissions.prompts: auto`）為 ommd 對外文件自述的「≈ CC bypassPermissions」路徑（`crates/oh-my-moda-cli/src/main.rs` AFTER_LONG_HELP）；`--print` 預設 `deny`。
- `/permission-mode` 斜線命令目前只回覆「Would set…」，不實際切換模式。
- ommd settings 載入為單一 file 層（第一個可讀檔勝出）＋ 一個 managed 層（`$OMD_MANAGED_SETTINGS_FILE` 或 `/etc/oh-my-moda/managed-settings.json`），非逐檔合併。

本 REQ 規格化這兩個閘門鍵在 ommd 的語意，並誠實標註 ommd 與 CC 的結構性差異（單一 file 層、無模式循環 UI、prompts 軸與 mode 軸正交）。

# Claude Code 行為（來源）

來源一（settings 參考，`permissions.disableBypassPermissionsMode`），逐字原文：

> Prevent anyone from entering `bypassPermissions` mode. A session started with the `--dangerously-skip-permissions` flag then opens in another permission mode, such as the one in the `permissions.defaultMode` setting. Claude Code also ignores an `agent definition's` `permissionMode: bypassPermissions`, so the subagent runs with the parent session's permission mode.
>
> Scope: Any file. Typically set in managed settings to enforce organizational policy.
>
> Type: the string "disable"
>
> Default: unset
>
> Per-session overrides: this key takes precedence over `--dangerously-skip-permissions`, which Claude Code ignores while the key is set
>
> settings.json
> { "permissions": { "disableBypassPermissionsMode": "disable" } }
>
> Before v2.1.223, Claude Code applied the frontmatter permission mode even with bypass disabled.

【來源: https://code.claude.com/docs/en/settings（settings reference，2026-12-05 讀取）】

來源二（settings 參考，`disableAutoMode` 與 `permissions` 物件列舉），逐字原文：

> Remove `auto mode` from the `Shift+Tab` cycle. Any session that would otherwise `start in auto mode`, whether from `--permission-mode auto`, a settings file, or the built-in default, starts in `default` instead. Administrators set it in managed settings to prevent developers in their organization from using auto mode.
>
> Scope: Any file. Most useful in managed settings, where users can't override it. Also accepted under `permissions` as `permissions.disableAutoMode`.
>
> Type: the string "disable"
>
> Default: unset
>
> settings.json
> { "disableAutoMode": "disable" }

> Every `permissions.*` key below nests under this object. Scope: Any file. Type: object with `allow`, `ask`, `deny`, `additionalDirectories`, `blockReadsOutsideWorkingDirectories`, `blockWritesOutsideWorkingDirectories`, `defaultMode`, `denyInsteadOfPrompting`, `disableBypassPermissionsMode`, and `disableAutoMode`. Default: unset

【來源: https://code.claude.com/docs/en/settings（settings reference，2026-12-05 讀取）】

來源三（settings 參考，precedence 之 Locks 類別），逐字原文：

> Locks — Applies the strictest value any source sets. When no source sets a strict value, applies a looser value only from the highest source
> - `allowManagedPermissionRulesOnly`, `permissions.disableBypassPermissionsMode`, and other boolean or enum locks — Restriction

【來源: https://code.claude.com/docs/en/settings（settings reference — precedence，2026-12-05 讀取）】

來源四（settings 參考，`permissions.defaultMode` 的 auto/bypass 範圍限制；與本 REQ fallback 語意相關），逐字原文：

> Scope: Any file. auto and bypassPermissions don't take effect from project or local settings, so set them in `~/.claude/settings.json` instead. Before v2.1.257, bypassPermissions took effect from any file.

【來源: https://code.claude.com/docs/en/settings（settings reference，2026-12-05 讀取）】

來源五（changelog 版本錨點）：

- `## 2.1.69` — "[VSCode] The permission mode picker now respects `permissions.disableBypassPermissionsMode` from your effective Claude Code settings (including managed/policy settings) — when set to `disable`, bypass permissions mode is hidden from the picker"
- `## 2.1.110` — "Fixed `PermissionRequest` hooks returning `updatedInput` not being re-checked against `permissions.deny` rules; `setMode:'bypassPermissions'` updates now respect `disableBypassPermissionsMode`"
- `## 2.1.223` — "Before v2.1.223, Claude Code applied the frontmatter permission mode even with bypass disabled."（前述 settings 參考原文）
- `## 2.1.251` — "Fixed managed-settings `disableAutoMode` arriving mid-session not moving an already-running auto-mode session back to default mode"
- `## 2.1.295` — "Fixed Desktop and SDK sessions refusing to switch back to auto mode until restart after `disableAutoMode` was removed from settings"
- `## 2.1.326` — "Changed terminal and VS Code sessions in organizations with the Claude Code + Cowork HIPAA configuration to start in auto mode by default; `disableAutoMode` turns it off"
- `## 2.1.328` — "Changed plan mode and Bash prompts for Opus 4.6 and Sonnet 4.6 on third-party providers to use and offer auto mode, as on newer models; `disableAutoMode` turns both off"
- `## 2.1.332` — "Changed terminal and VS Code sessions moved to Sonnet 5 or 5.5 on Bedrock Mantle, Agent Platform and Foundry to start in auto mode if no mode is set; set `disableAutoMode` to `\"disable\"` to stop it"
- `## 2.1.207` — "Auto mode is now available without `CLAUDE_CODE_ENABLE_AUTO_MODE` opt-in on Bedrock, Vertex AI, and Foundry; disable via `disableAutoMode` in settings"

【來源: https://code.claude.com/docs/en/changelog（2026-12-05 讀取；以 `## <version>` 標題定位）】

補充脈絡（ommd 現況，2026-12-05 讀取）：
- `crates/oh-my-moda-config/src/settings.rs`：`PermissionsSettings { mode, prompts, allow, deny, ask }`；`PermissionMode` 預設 `Manual`；serde 無 rename（JSON 值須與變體名一致，如 `"BypassPermissions"`）。`load_with_report`：managed 層（`$OMD_MANAGED_SETTINGS_FILE` 或 `/etc/oh-my-moda/managed-settings.json`，存在才讀）＋ 單一 file 層（第一個可讀檔勝出：`$OMD_SETTINGS_FILE` → `ommd.json`/`ommd.yaml|yml` → `.claude/settings.json`/`.claude/settings.yaml|yml` → `~/.claude/settings.json`）；兩層規則合併 `allow`/`deny`/`ask`（managed 在前），`mode` 不合併（file 層整體覆寫預設、managed 存在時 managed 的 `permissions` 物件整體先於 file 層？——注意：`merge_and_validate` 僅拼接規則陣列，`mode` 取自 file 層；若無 file 層則取 managed 的 `mode`）。
- `crates/oh-my-moda-config/src/permission.rs`：`decide()` 矩陣（deny > ask > allow > mode）：`Auto`／`BypassPermissions` → `Decision::Allow`；`DontAsk` → `Decision::Deny`；fail-closed 時 `Allow` 被 clamp 為 deny（FR-153-05 家族）。
- `/permission-mode`（`slash_commands.rs`）目前只回覆 would-set 訊息，不切換模式；ommd 無 Shift+Tab 模式循環、無 auto 分類器、無 mode CLI 旗標。
- `AFTER_LONG_HELP`（`crates/oh-my-moda-cli/src/main.rs`）白紙黑字：「ommd --permission-prompts auto ~ CC bypassPermissions (NOT "auto"): everything allowed except deny rules」「ommd auto != CC auto — ommd has NO classifier safety net」。
- BOOT-3-redo（`docs/test-reports/BOOT-3-redo.md:79`）：真實 settings 的 `permissions.defaultMode: "auto"` ommd 不識別。
- 未實作：`--dangerously-skip-permissions`（REQ-019）、`permissions.defaultMode`（無對應 REQ）、agent frontmatter `permissionMode`。

# 使用者故事

作為一個受公司/團隊 managed settings 約束的 ommd 使用者（或代表組織的 IT／安全管理者），我希望在 managed settings 寫入 `"disableBypassPermissionsMode": "disable"` 或 `"disableAutoMode": "disable"` 之後，這台機器上任何 ommd session 都無法進入全自動放行模式——不論使用者在自己的 project settings 寫了什麼、不論 CLI 帶了什麼旗標、不論 repo 裡的 `.claude/settings.json` 怎麼設——而且回退是可預期的（固定回到 Manual），並在啟動時明確警告我「為什麼我的 BypassPermissions 設定沒生效」，而不是靜默無視。

# 功能需求 (FR)

- FR-173-01（閘門鍵與位置）：ommd 讀取兩個閘門：(a) `permissions.disableBypassPermissionsMode`；(b) `disableAutoMode`（top-level）與其等價別名 `permissions.disableAutoMode`（兩處同時出現時取 OR，語意相同）。兩閘門互相獨立。未出現的鍵 = 未設。
- FR-173-02（any-true-wins／不可覆寫）：任一已載入的設定檔（managed、`OMMD_SETTINGS_FILE`、local、專案、使用者）設 `"disable"`，閘門即生效；任何一層設 `false` 或不設皆不得解除其他層設下的 `"disable"`。閘門無程式內解除途徑（allow 規則、env var、CLI 旗標皆不得，包括 `--safe-mode`；managed 檔的位置依 REQ-051 FR-051-06，環境變數不能取代已存在的系統檔）；恢復方式僅「移除所有設 `"disable"` 的鍵並重啟」。
  - **逐檔判定（v0.10.0 起，D-175）**：閘門在各檔合併之前逐檔判定，再取聯集，不得使用依優先序覆蓋後的值。優先序較低的檔案只要有載入，其中的 `"disable"` 就生效；同一層有多個檔案時（例如 `~/.ommd` 與 `~/.claude`）也一樣。依 FR-173-03 視為啟用的歧義值同此規則。
  - **auto 閘門的兩個位置**（頂層與 `permissions` 內）跨檔也取 OR：一個檔案的頂層 `false` 不得解除另一個檔案 `permissions` 內的 `"disable"`，反之亦然。
  - **專案與 local 檔**：可以啟用閘門，未信任的資料夾也一樣，因為只會收緊；不能解除。
  - **不進入判定的檔案**：`--setting-sources` 排除的檔案。無法解析的檔案依 fail-closed 處理。
  - **v0.8.0、v0.9.0 的已知限制**：檔案層只採用第一個可讀檔，其他檔不進入判定；不回移修正（PM 2026-12-23）。
  - **CC 依據**：文件列為 Locks，「Applies the strictest value any source sets」（來源三）。CC 2.1.356 實測（2026-12-23）：使用者層 `"disable"`，專案或 local 設 `false`（兩個閘門、含 `permissions` 別名）→ 閘門仍生效；未信任專案的 `"disable"` 也生效。CC 把 `false` 視為無效值，該檔整份不載入並警告；ommd 依 FR-173-03 接受 `false` 為「未啟用」。
- FR-173-03（值語意，fail-closed on ambiguity）：閘門鍵的值為字串 `"disable"`（大小寫敏感，與 CC 對齊）時閘門啟用；值為 `false` 或缺席時不啟用；**其他一切值（`true`、`"yes"`、`1`、`null`、物件、陣列）一律視為啟用閘門**並輸出警告（fail-closed：歧義倒向「鎖住」側；代價僅為失去自我放行能力，且可隨時以修正設定恢復）。此條偏離 CC「僅 `"disable"` 生效」的字面語意，理由見 OQ-3。
- FR-173-04（bypass 閘門 — settings 層）：閘門生效時，`permissions.mode: "BypassPermissions"` 不生效，effective mode 回退 `Manual`；啟動時輸出 FR-173-09 定義的機讀警告（鍵名、來源檔、requested=BypassPermissions、fallback=Manual）。
- FR-173-05（bypass 閘門 — 其他進入路徑）：閘門生效時：
  (a) 若未來實作 REQ-019 的 `--dangerously-skip-permissions`，該旗標被忽略並警告（對齊 CC「flag ignored while the key is set」）；
  (b) `permissions.prompts: auto` ／ `--permission-prompts auto` **同受本閘門約束**（PM 2026-12-05 OQ-2 裁決：ommd 文件自述其 ≈ CC bypassPermissions；不納入則 managed 端閘門形同虛設）。閘門啟用時 `prompts: auto` 不生效，工具呼叫依 Manual 模式處理（與 bypass 回退一致）；
  (c) 若未來 ommd 支援 agent definition `permissionMode`（subagent frontmatter）：`permissionMode: bypassPermissions` 被忽略，該 subagent 以父 session 的 effective mode 執行（CC v2.1.223+ 語意）；
  (d) `/permission-mode`（及未來任何切換模式的入口）不得產生 BypassPermissions 為 effective mode 的結果（無論以明示切換或 no-op 實作，最終 effective mode 不得為 BypassPermissions）。
- FR-173-06（auto 閘門）：`disableAutoMode` 閘門生效時：(a) `permissions.mode: "Auto"` 不生效，effective mode 回退 `Manual`，並輸出機讀警告；(b) 任何會使 session 以 auto 啟動的途徑（現行：settings；未來：CLI 旗標、內建預設變更）一律回退 `Manual`；(c) ommd 目前無模式循環 UI 與 auto 分類器，本條僅約束 mode 取值；若未來加入模式循環，auto 不得出現於循環中（對齊 CC 移除 Shift+Tab 項）；(d) 本閘門與 bypass 閘門互不影響。
- FR-173-07（不放寬、不弱化 deny）：閘門只移除「自我放行」模式，不改變 deny／ask／allow 規則與決策順序；deny 永遠勝出（FR-153-05 不變）；fail-closed（settings 解析失敗）路徑不受閘門影響，兩者疊加時都偏安全。
- FR-173-08（fallback 目標）：fallback 固定為 `Manual`（ommd 預設），不引入「回退到 defaultMode」語意（ommd 無 `defaultMode`；PM 2026-12-05 OQ-1 裁決：fallback 固定 Manual；`permissions.defaultMode` 別名為另案，不併入本 REQ，OQ-4）。fallback 為決定性行為，與其他設定無關。
- FR-173-09（警告格式與管道）：閘門啟用導致 mode 被覆寫時，啟動於 stderr 輸出**單行**機讀警告，格式：`warning: permission-mode-gate key=<閘門鍵> source=<來源檔絕對路徑> requested=<原始 mode> fallback=Manual`。要求：單行、無 ANSI、不得含憑證／settings 內容／環境變數值；由既有 `warning_lines()` 管道輸出（不另起管道）；每個閘門每次啟動至多一行；互動與 `-p` 皆輸出。
  - **`source` 與 `key` 必須指向實際啟用閘門的檔案與鍵**：該檔案內確實有啟用閘門的值。值為 `false`、沒有閘門鍵或只有空 `permissions` 的檔案，不得列為來源，即使它的優先序最高。
  - 多個檔案都啟用時，只列一個：managed 優先，其次依設定優先序由高到低取第一個啟用的檔案（ommd 自訂）。同一檔案的兩個 auto 位置都啟用時，列頂層的 `disableAutoMode`。
  - 歧義值警告（FR-173-03）的檔案路徑，也必須是含有該值的檔案。
- FR-173-10（零副作用）：閘門判定於 settings 載入期完成，純記憶體比較；零模型請求、零網路 I/O、零檔案寫入、零額外行程、O(已載入層數)。
- FR-173-11（可見性）：`/permissions`（權限規則檢視命令）輸出須追加一行標示閘門狀態（啟用／未啟用＋來源），使互動 session 可查。格式不拘，須含閘門鍵名與來源；來源的選取規則同 FR-173-09。
- FR-173-12（向後相容）：未設任一閘門鍵時，ommd 行為與現行逐位元一致（啟動無新 warning、無新輸出、無效能回退）；`cargo test --workspace` 全數通過。
- FR-173-13（mode 解析一致性）：閘門判定以 `PermissionMode` 列舉值為準（型別安全），不做字串比對；閘門發生在 mode 進入決策矩陣（`permission.rs::decide()`）之前——即 FR-173 改的是「effective mode 的計算」，不是 `decide()` 的邏輯。
- FR-173-14（獨立 fail-safe）：閘門自身的任何內部錯誤（如 lock 中毒）→ 視為閘門啟用（鎖住側），不得 panic、不得放行。

# 非功能需求
- NFR-173-01：零新增模型請求／網路 I/O／檔案寫入（FR-173-10）；可由 mock transport 請求計數驗證。
- NFR-173-02：未設閘門時行為與現行完全一致（FR-173-12）。
- NFR-173-03：決定性：相同 settings 輸入必得相同 effective mode 與相同警告輸出。
- NFR-173-04：閘門不可被 settings 內任何機制解除（無 "enable" 對應鍵）；唯一解除方式為移除所有 `"disable"` 值並重啟。
- NFR-173-05：啟動路徑延遲增量 <1ms（純記憶體比較）。
- NFR-173-06：警告行不得包含任何機密（FR-173-09）；不得被 `--output-format json` 的 stdout 汙染——警告走 stderr，stdout 契約不變。

# 驗收條件（可測試）
- AC-173-01（bypass 閘門基本）：file 層設 `permissions.mode="BypassPermissions"`、`permissions.disableBypassPermissionsMode="disable"` → 啟動後 effective mode=Manual（以行為驗證：無規則命中時 `-p` 下工具呼叫被拒絕、互動下逐次洵問）；stderr 含 `permission-mode-gate` 且含 `key=permissions.disableBypassPermissionsMode`、來源路徑、`requested=BypassPermissions`、`fallback=Manual`。
- AC-173-02（跨層 any-true-wins）：managed 設閘門、file 層設 mode=BypassPermissions（file 層未設閘門）→ 閘門生效（fallback Manual）；file 層設 `"disableBypassPermissionsMode": false` → 仍生效；managed 未設、file 層設 `"disable"` → 生效。
- AC-173-03（auto 閘門）：`permissions.mode="Auto"` + top-level `disableAutoMode="disable"` → effective Manual；改用 `permissions.disableAutoMode="disable"` 別名 → 同樣生效；未設任何 auto 閘門 → mode=Auto 行為與現行一致（無新 warning）。
- AC-173-04（閘門互相獨立）：僅設 `disableAutoMode`，mode=BypassPermissions → BypassPermissions 仍生效；僅設 `disableBypassPermissionsMode`，mode=Auto → Auto 仍生效。
- AC-173-05（歧義值 fail-closed）：`disableAutoMode: true` → 閘門啟用＋警告含 `true`；`disableAutoMode: "yes"` → 啟用＋警告；`disableAutoMode: false` → 不啟用；`disableAutoMode: 1`／`null`／JSON 物件 → 啟用＋警告。
- AC-173-06（deny 不變）：閘門啟用（fallback=Manual）＋ deny 規則 → 命中 deny 的呼叫仍被拒絕，拒絕訊息含 deny 規則資訊（FR-153-05 路徑），非改走 Manual prompt。
- AC-173-07（零新增請求）：mock transport 計數，閘門啟用與否兩情境下同一任務的 API 請求數一致。
- AC-173-08（向後相容）：未設任何閘門鍵，`cargo test --workspace` 全數通過；啟動輸出與現行無差異。
- AC-173-09（警告管道）：`--output-format json -p …` 執行，stdout 為合法 JSON 且不含 `permission-mode-gate`；警告僅見於 stderr；警告行經 `rg -e 'sk-|api[_-]?key|token'` 無匹配。
- AC-173-10（/permissions 可見性）：互動 session 執行 `/permissions`，輸出含閘門狀態行（啟用時含閘門鍵名與來源；未啟用時明示未啟用）。
- AC-173-11（mode 入口封鎖）：閘門啟用時，無論透過何種現有或未來入口要求 Auto/BypassPermissions，effective mode 不得為二者；現行 `/permission-mode auto` 不得產生 Auto effective mode。
- AC-173-12（fail-closed 疊加）：settings 解析失敗（fail_closed）＋閘門鍵設 `"disable"` → 兩者同時生效（mode 回退 Manual 且 allow 被 clamp deny），無 panic。
- AC-173-13（prompts=auto 納入閘門）：`permissions.prompts: "auto"`（或 `--permission-prompts auto`）＋ `permissions.disableBypassPermissionsMode: "disable"` → `prompts: auto` 不生效（工具呼叫依 Manual 模式詢問／拒絕）；stderr 含 `permission-mode-gate`；閘門未設時 `prompts: auto` 維持現行行為。

## D-175：多個設定檔並存（v0.11.0）
共同條件：隔離 HOME、本機 stub；模型呼叫 `touch <標記檔>`，以標記檔是否存在判定。模式以 `--permission-mode` 指定，或寫在使用者層，因為專案層的放行模式會被忽略（D-117）。「閘門生效」＝標記檔不存在，且 stderr 恰有一行該閘門的 `permission-mode-gate` 警告。

- AC-173-14（高層 `false` 不解除低層）：下列每一組，高層設 `false`、低層設 `"disable"` → 閘門生效，`source` 為低層檔案的絕對路徑。兩個閘門各測一次；第 2 組互動與 `-p` 都測。其餘的層別兩兩組合以單元測試涵蓋。
  1. `~/.ommd/settings.json` 對 `~/.claude/settings.json`
  2. 專案 `.claude/settings.json` 對 `~/.ommd/settings.json`
  3. `.claude/settings.local.json` 對專案 `.claude/settings.json`
  4. `OMMD_SETTINGS_FILE` 對 `~/.ommd/settings.json`
- AC-173-15（auto 的兩個位置）：高層頂層 `disableAutoMode: false`、低層 `permissions.disableAutoMode: "disable"`，以及位置對調 → 都生效；`key` 為低層實際使用的鍵名，分類器沒有收到請求。
- AC-173-16（來源標示）：
  - 高層檔案沒有閘門鍵，或只有 `"permissions": {}`，低層設 `"disable"` → `source` 為低層檔案。
  - 專案與使用者層都設 `"disable"` → `source` 為專案檔；再加上 managed 也設 → `source` 為 managed 檔。都只有一行。
  - 高層 `false`、低層為歧義值 `true` → 閘門生效，歧義值警告與 `source` 都指向低層檔案。
  - 上述第一種情況在互動模式執行 `/permissions` → 顯示的來源與警告相同。
- AC-173-17（不誤鎖）：所有檔案都沒有閘門鍵，或都設為 `false` → `bypassPermissions` 執行命令，`auto` 送分類器，沒有閘門警告。只有被 `--setting-sources` 排除的檔案設 `"disable"` → 不生效。
- AC-173-18（未信任資料夾）：未信任的專案檔設 `"disable"`，`-p --permission-mode bypassPermissions` → 閘門生效，`source` 為專案檔的絕對路徑。

# 開放問題（2026-12-05 PM 裁決，見 handoff/SA-172-175-pm-ruling.md）
- OQ-1【已裁決】：fallback 固定 **Manual**；不引入 defaultMode fallback 語意。
- OQ-2【已裁決】：`--permission-prompts auto`／`permissions.prompts: auto` **納入 bypass 閘門**（受 disableBypassPermissionsMode 約束）；理由：ommd 文件自述其 ≈ CC bypassPermissions，不納入則 managed 端閘門形同虛設。（FR-173-05(b) 已落地）
- OQ-3【已裁決】：歧義值 fail-closed **接受**（非 `"disable"` 且非 `false` → 啟用＋警告；偏離 CC 字面，理由：寧鎖不放，且可隨時以修正設定恢復）。
- OQ-4【已裁決】：`permissions.defaultMode` 別名**另案**，不併入本 REQ。
- OQ-5【已裁決】：不做 settings 熱更新／watcher；僅啟動時評估（與現行架構一致）。
- OQ-6【已裁決】：`/permissions` 閘門狀態行之欄位格式由 Lead 於派工單定稿；PM 不規定。
- OQ-7【已裁決】：確認——閘門回退不產生 denial 事件，不計入 `permission_denials`（REQ-171）；警告不進 transcript。
- OQ-8【已裁決】：FR-173-05(c) subagent `permissionMode: bypassPermissions` 保留條款接受（未落地功能不構成驗收項）。

# 相依
- REQ-002-permission-mode.md（Mode 全集與 `/permission-mode`；本 REQ 約束其 Auto／BypassPermissions 可達性）
- REQ-011-config-layers.md（settings 層與 managed 層；閘門評估的載體；「file 層單一化」只適用 v0.8.0、v0.9.0）
- REQ-153-permission-model.md（`decide()` 矩陣與 fail-closed；FR-173-13 插入點）
- REQ-128-denyInsteadOfPrompting.md（deny 語意參照；閘門不觸碰 deny）
- REQ-019-allow-dangerous-skip-permissions.md（未實作；閘門為其落地的先決條件）
- REQ-172-block-outside-working-directories.md（同批硬化；正交：路徑圍欄 vs 模式閘門）
- REQ-171-denial-surfacing.md（邊界：閘門警告非 denial 事件；OQ-7）

# 相關但不在本 REQ 範圍
- `--dangerously-skip-permissions` 旗標本身的實作（REQ-019；本 REQ 只規定「已實作時閘門優先」）
- `permissions.defaultMode` 別名（OQ-4；另案）
- Shift+Tab 或任何模式循環 UI（ommd 無；FR-173-06(c) 僅鎖未來實作）
- ommd auto mode 的分類器（不存在；ommd 文件自述無安全網）
- deny 規則、denyInsteadOfPrompting 語意變更（REQ-128／REQ-153）
- fail-closed 的整體 fail-open/fail-closed 政策（REQ-011 範疇）
- managed settings 熱更新（OQ-5）
- CC 的 `skipDangerousModePermissionPrompt`／`skipAutoPermissionPrompt`（ommd 無對應一次性提示）
- Bedrock/Vertex/Foundry 供應商差異化預設（ommd 無此維度；CC changelog 2.1.207/326/328/332 僅作來源記錄）
- VS Code 擴充的 mode picker（ommd 無 VS Code 介面）

# 建議里程碑
**M3（PM 裁決 2026-12-05）**。理由：屬權限硬化批次，與 REQ-171（denial surfacing）、REQ-172（block outside working directories）同主題；不改任何現行預設（未設鍵 = 零變更），風險低；依賴 REQ-002／REQ-011／REQ-153（皆已落地）。不插 M2 佇列；排程時點由 Lead 決定。**裁決僅定里程碑與 OQ，不構成實作授權**；未經 Lead 排程不得派工。

# 變更紀錄
- 2026-12-05：初版（SA 巡檢新增；來源：CC settings reference（disableBypassPermissionsMode 自 v2.1.223 起約束 agent frontmatter、2.1.69 VS Code picker、2.1.110 PermissionRequest setMode、disableAutoMode 自 v2.1.207 起、2.1.251 中途到達、2.1.326/328/332 供應商預設、2.1.295 Desktop/SDK）、settings precedence（Locks）、changelog，2026-12-05 讀取；ommd 現況：無閘門、無 defaultMode、mode 僅 settings 載入、Auto/BypassPermissions 無條件 Allow、`/permission-mode` 為 no-op 訊息、BOOT-3-redo 記錄 defaultMode 不識別）。
- 2026-12-05：落地 PM 裁決（handoff/SA-172-175-pm-ruling.md）：OQ-1～OQ-8 全數裁決（fallback=Manual；`prompts: auto` 納入 bypass 閘門並新增 AC-173-13；歧義值 fail-closed 接受；defaultMode 別名另案；無熱更新；閘門不產生 denial 事件）；里程碑 M3（PM 裁決，不插 M2）。
- 2026-12-23：FR-173-02 寫明 `--safe-mode` 與環境變數都不能解除閘門（D-174，REQ-051）。
- 2026-12-23：依 PM 派工（/home/ubuntu/Workspace/oh-my-moda/handoff/SA173-D163-findings-pm.md ）修訂 FR-173-02 的註：v0.10.0 起逐檔判定，「只採用第一個可讀檔」只適用 v0.8.0、v0.9.0。FR-173-09、FR-173-11 補來源標示規則；新增 AC-173-14～18（D-175）。
