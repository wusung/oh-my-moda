**Task ID:** D-191（規格：專案層 `autoMode` 不採用；另確認專案層放寬 sandbox 與資料夾信任的關係）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**Priority:** Medium
**Background:** swe 於 D-114 讀碼發現，專案層的 `autoMode` 與放寬 sandbox 的設定不受資料夾信任控管。PM 已對照 CC 文件並以 v0.10.0-rc.6（c840e208b）實測。

**PM 已查證：**
1. **CC 的 `autoMode`：** 只讀使用者層 `~/.claude/settings.json`、managed、`--settings`／SDK；不讀 `.claude/settings.json` 與 `.claude/settings.local.json`，與是否信任資料夾無關。依據：https://code.claude.com/docs/en/auto-mode-config 「Where the classifier reads configuration」、https://code.claude.com/docs/en/settings-reference 的 `autoMode`（Scope: User or managed）。
2. **ommd 現況：** `ommd auto-mode config` 會列出兩個專案檔的 `allow` 與 `environment`。但分類器請求目前不含任何 `autoMode` 規則（使用者層的也沒有，屬 D-119），所以專案規則現在還不能放寬自動核准；D-119 一完成就會成為實際漏洞。
3. **CC 的 sandbox：** repo 的設定檔預設可以放寬 Bash sandbox，只有 managed 或 `--settings` 能鎖定（https://code.claude.com/docs/en/sandbox-admin-config 「Limit how a repository can loosen Bash sandboxing」）。ommd 已由 REQ-073 FR-073-09（SA-317）照此定案，PM 不另立缺陷。

**Scope：**
1. REQ-067（或你認為合適的 REQ）新增條文與 AC：`autoMode` 只採用使用者層、managed、`--settings`；專案層與 local 層（含 `./ommd.*`）一律忽略，已信任的資料夾也一樣。適用分類器、`auto-mode config`、`critique` 與其他讀取處。一併結案 REQ-067 開放問題中「專案層級的 autoMode」一項。
2. 以本機 CC 實測：專案檔寫了 `autoMode` 時，CC 有沒有提示；ommd 照做。`OMMD_SETTINGS_FILE` 屬於哪一層也請寫明。
3. 以本機 CC 實測：從未信任的資料夾執行 `claude -p`，專案層放寬 sandbox 的設定是否生效。permissions 文件的「What runs before you trust a folder」表沒有列這一項。結果與 FR-073-09、REQ-293 不一致時才修訂，一致就在 REQ 註明依據。

**Constraints:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；指令用 Bash tool 實際執行並貼真實輸出；改 repo 檔用 Edit／Write；隔離 HOME、本機 stub、假金鑰；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
**Done when:** 條文與 AC 已 commit，Reply 寫明實測結果與 commit，並通知 pm。

## Reply

**Done：** 條文已提交 `dbee5b8bd`（sa，2026-12-23），待 PM 採用。

**1. 條文（REQ-067）**
- FR-067-07：`autoMode` 只採用使用者層、managed、`--settings`；專案層與 local 層（含 `./ommd.*`）一律不採用，與信任無關，適用所有讀取處。`OMMD_SETTINGS_FILE` 與 `--settings` 同一層，採用。
- FR-067-08：專案檔有 `autoMode` 時只寫 debug log 一行，畫面與 stderr 不提示。
- AC-067-06～10。開放問題「專案層級的 autoMode」已結案。
- 從家目錄啟動時，`./.claude/settings.json` 就是使用者層檔案，照常採用（CC 實測相同）。判定同 FR-293-13，現有的 `project_mode_guard.rs` 已有這項判定。

**2. CC 2.1.357 實測：專案檔的 `autoMode`**
- `.claude/settings.json`（已信任、未信任）與 `.claude/settings.local.json`（已信任）的規則，都沒有出現在 `auto-mode config` 與送往模型端點的請求；使用者層與 `--settings` 的都有。
- stderr 與互動畫面沒有提示，只有 debug log：`[WARN] settings autoMode in projectSettings ignored — only user/flag/managed settings may set classifier rules (projectSettings and localSettings are repo-controllable)`
- `critique` 只有專案檔有規則時回 `No custom auto mode rules found.`，不送請求。
- managed 未實測，以文件為準。

**3. CC 2.1.357 實測：未信任的資料夾以 `-p` 執行，專案層放寬 sandbox**

| 專案層或 local 層的設定 | 未信任 | 已信任（只測專案層） |
|---|---|---|
| 沒有放寬（對照） | 外部寫入、連線都擋下 | 相同 |
| `enabled: false` | 寫入、連線都成功 | 相同 |
| `excludedCommands: ["touch *"]` | 寫入成功 | 相同 |
| `filesystem.allowWrite` | 寫入成功 | 相同 |
| `network.allowedDomains` | 連線成功 | 相同 |

- 都沒有警告。結果與 FR-073-09 一致，行為不改；REQ-073 註明依據，AC-073-09 補未信任一例。REQ-293 不需修訂。

**4. 範圍外的發現（請 PM 決定是否登錄）**
- **`$defaults`：** CC 的類別陣列可寫 `"$defaults"`，展開為內建規則再加上自訂的（實測 allow 由 16 變 17 條）。ommd 的 `crates` 沒有這個字串，也沒有 REQ 或 backlog 提到；照 CC 文件寫的設定會失去全部內建規則，包括 `soft_deny`。
- **managed 與使用者層：** CC 文件寫明各層合併。ommd v0.10.0-rc.6 實測，managed 的 `allow` 會取代使用者層的，讀碼是整個 `autoMode` 區段取代（`layer_merge.rs` 的 `overlay_managed`）。
- 兩者目前只影響 `config` 與 `critique`；D-119 完成後會影響分類器，建議在那之前處理。
