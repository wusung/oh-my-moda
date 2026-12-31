# 功能說明
Claude Code 2.1.331 起，外掛 manifest 支援 `optionalDependencies`：在清單中列出的外掛會隨列出它的外掛一併安裝，且每個被列出的外掛可以各自停用或解除安裝。本 REQ 規範 ommd 外掛管理（`ommd plugin`）對 `optionalDependencies` 的對應行為。

# Claude Code 行為（來源）
Claude Code 2.1.331（2026-11-23）changelog，Added 節，逐字原文：

> Added
> `optionalDependencies`
> to plugin manifests: plugins that install with the plugin listing them and can be disabled or uninstalled on their own

【來源: https://code.claude.com/docs/en/changelog（2.1.331, 2026-11-23）】

補充脈絡（不改寫來源語意）：
- 來源只明示兩點：(1) `optionalDependencies` 列出的外掛會隨列出它的外掛一併安裝；(2) 每個被列出的外掛可以各自被停用（disable）或解除安裝（uninstall）。
- 來源未說明：欄位型別與語法（字串／物件／陣列、版本範圍、是否支援 `name@marketplace` 或 `owner/repo` 指定來源）、遞移依賴、安裝失敗時的行為（中止 vs 警告 vs 略過）、與 `engines["claude-code"]` 版本閘控（REQ-131）的互動、與 `prune`/`autoremove` 的互動、既有安裝的升級路徑。這些列為開放問題，不自行發明。
- 「optional」一詞與 npm 的 `optionalDependencies` 同名，但不得假定 npm 語意（例如「安裝失敗不中止」）自動適用；僅採用來源明示的行為。
- 本 REQ 不涵蓋 `claude plugin validate` 對此欄位的檢查語意（若上游存在）；列為開放問題。

# 使用者故事
作為外掛作者，我希望在 manifest 中宣告選用的依賴外掛，使用者安裝我的外掛時一併帶入這些依賴，且使用者可以個別停用或移除它們，而不必手動逐一安裝；作為使用者，我希望帶入的依賴在 `plugin list` 中可辨識，且能單獨停用或解除安裝而不影響主外掛。

# 功能需求 (FR)
- FR-135-01：`ommd plugin install <plugin>` 安裝外掛時，若其 manifest 含 `optionalDependencies`，系統必須一併安裝所列的每個外掛（來源解析沿用既有 `plugin@marketplace`／市場解析路徑）。
- FR-135-02：被 `optionalDependencies` 帶入的外掛必須被記錄為「由依賴帶入」（區別於頂層手動安裝），供 `list` 顯示與 `prune` 決策使用。
- FR-135-03：`ommd plugin disable <dep>`／`ommd plugin uninstall <dep>` 必須能對帶入的外掛個別生效，且不影響列出它的主外掛的啟用狀態。
- FR-135-04（PM 2027-01-01 改，照 CC 實測）：`optionalDependencies` 整欄給字串時忽略該欄，`ommd plugin install` 照常安裝主外掛、結束碼 0；忽略提示沿用 SA-148。`validate` 語意與非字串／物件元素的行為待 sa 實測。
- FR-135-05：optionalDependency 無法安裝時，在開放問題裁決前，系統必須明確回報每個未能安裝的項目（含原因），不得靜默略過、也不得假裝成功。
- FR-135-06：`ommd plugin list` 必須能區分頂層安裝與由 `optionalDependencies` 自動帶入的外掛（例如以欄位或標註呈現來源）。

# 非功能需求
- NFR-135-01：optionalDependencies 的解析與安裝不得引入 manifest 以外的新網路來源；來源解析沿用既有 marketplace 路徑。
- NFR-135-02：安裝失敗不得在外掛資料庫留下不一致狀態：要嘛完整記錄帶入的依賴關係，要嘛整體回滾並標記失敗。
- NFR-135-03：錯誤訊息必須指出是哪個 manifest 的哪個 `optionalDependencies` 項目出問題。

# 驗收條件（可測試）
- AC-135-01：fixture 外掛 A 的 manifest 宣告 `optionalDependencies: [B]`；執行 `ommd plugin install A` 後，`ommd plugin list` 同時顯示 A 與 B，且 B 標註為由依賴帶入。
- AC-135-02：`ommd plugin disable B` 後 B 為 disabled、A 維持 enabled；`ommd plugin enable B` 可復原 B。
- AC-135-03：`ommd plugin uninstall B` 成功且 A 不受影響；再次 `ommd plugin list` 不再列出 B。
- AC-135-04：optionalDependencies 指向不存在的外掛時，`ommd plugin install A` 的輸出明確列出未能安裝的項目與原因；退出碼行為依開放問題裁決前的暫行語意（不得靜默成功）。
- AC-135-05：`optionalDependencies` 整欄為字串的 manifest，`ommd plugin install` 結束碼 0、主外掛安裝成功、不帶入任何相依。
- AC-135-06：安裝後 B 由依賴帶入的關係可由 `ommd plugin list` 查得。`--json` 輸出不在本項，屬 SA-446。

# 開放問題（待確認，不自行決定）
- `optionalDependencies` 的欄位型別與語法：字串、物件或陣列？是否支援版本範圍、`name@marketplace`、`owner/repo`？
- 遞移依賴（被帶入外掛自身的 `optionalDependencies`）是否支援；深度上限？
- 某個 optionalDependency 安裝失敗時的行為：整體中止、僅警告、還是略過——來源未明示；ommd 暫行採 FR-135-05 的明確回報語意。
- 與 `engines["claude-code"]`（REQ-131）的互動：帶入的依賴版本閘門不符時的處理（略過、警告、失敗）。
- 與 `prune`／`autoremove` 的互動：optional dep 是否屬於 auto-installed、主外掛解除安裝時是否一併移除。
- optional dep 在帶入前已存在（手動安裝或版本衝突）時的處理與保留策略。
- 是否也適用於 `--plugin-dir`／`--plugin-url`（單次會話載入）路徑，還是僅限持久安裝。
- marketplace manifest 是否也可宣告 `optionalDependencies`（針對 marketplace 內的外掛）。
- 是否需要完整性鎖定（lockfile／雜湊）。

# 相依
- REQ-063-plugin-command.md（install／uninstall／enable／disable／prune／list 主流程）
- REQ-131-plugin-engines-version-gate.md（版本閘門互動）
- REQ-044-plugin-dir.md、REQ-045-plugin-url.md（載入路徑是否適用之裁決）
- REQ-125-plugin-install-git-address.md（git 來源解析語法可能共用）

# 建議里程碑
M2 — 隨外掛管理面（REQ-063／REQ-131／REQ-132／REQ-133）同批實作。

## CC 2.1.358 實測（sa 2027-01-01；`docs/architecture/SA-140/`）

| 項目 | 結果 |
|---|---|
| 元素型別 | 字串名稱或 `{"name":…}` 皆可；整欄給字串 → 忽略 |
| 安裝 | `(+ 1 optional dependency: q)`；遞移安裝（`p→q→r`） |
| 找不到 | 主外掛照裝、結束碼 0：`optional dependency left out: nope@mk (not found in your marketplaces)` |
| 跨 marketplace | 不裝：`(from a marketplace that this plugin's marketplace does not allow, install it by name)` |
| 不相容（git 來源） | 主外掛照裝：`left out: q@mk (does not support this Claude Code version)`；本地資料夾來源則照裝並附 Note |
| 必要相依 `dependencies` 不相容 | 整個安裝失敗（結束碼 1） |
| 個別停用／解除安裝 | 可單獨 `disable q`；解除 `p` 後 `q` 保留並提示 `1 auto-installed dependency no longer needed: q. Run `claude plugin prune`…` |

- 與 triage「第一版不遞移」不同：CC 有遞移。
- **PM 裁決（2027-01-01）：照上表實測（含遞移安裝、跨 marketplace 不裝、失敗保留主外掛 exit 0）。**

## CC 2.1.358 實測：`SA-144` 待問項（sa 2027-01-01，`docs/architecture/SA-144/`）

離線、本機 marketplace、隔離 HOME。

| 項目 | 結果 |
|---|---|
| `prune` 非 TTY | 列出清單後印 `Not a TTY — run \`claude plugin prune -y\` to remove.`，不刪，結束碼 0 |
| `prune` TTY | `Remove? [y/N]`；答 `y` 後刪除並**一併刪除** `plugins/data/<id>` |
| `prune` 旗標 | `--dry-run`、`-s/--scope`（預設 user）、`-y`；別名 `autoremove` |
| 相依已停用；主外掛停用 | 都仍算需要，不列入 `prune` |
| 解除主外掛 | 提示 `N auto-installed dependencies no longer needed: …` |
| `list` 文字與 JSON | **都不標示**自動帶入；標示只在 `installed_plugins.json` 的 `auto: true` |
| `update`／`enable`，manifest 新增相依 | **帶入新相依**（`(+ 1 optional dependency: n)`）。設 `CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1` 時 `enable` 明說未檢查 |
| `install` 已安裝的主外掛 | 尚缺的相依會補上 |
| 曾解除的相依，再 `install` 主外掛 | 不帶回：`left out: q@mk (uninstalled or turned off earlier, install it by name to get it back)` |
| `--plugin-dir` | 不安裝相依 |
| `install` 旗標 | 沒有 `--force` |
| 整欄非陣列 | `validate` 警告 `must be a list of plugin names … ignored at load time`，結束碼 0 |
| 陣列含非字串、非法名稱 | 逐項警告（`optionalDependencies[i]`），略過該項，其餘照裝 |
| 物件元素 `{"name":…,"version":…}` | 接受 |
| 相依 `defaultEnabled: false` | 安裝但停用：`s (off by default)`；作為必要 `dependencies` 時則啟用 |
| 跨 marketplace | 未列 `allowCrossMarketplaceDependenciesOn` → `left out … does not allow, install it by name`；列了才裝 |
| 同名異來源（已裝 `q@mk2`，相依解析為 `q@mk`） | 兩個都安裝，沒有訊息 |
| `--json` 下的 `left out` | 在 stdout 那一行的 `message` 內 |

**PM 裁決（2027-01-01）：上表照 CC。**
- `update`／`enable` 帶入新宣告的相依（取代「只提示」；跨 marketplace 限制照舊適用）。
- `prune`：非 TTY 須 `-y`，TTY 問 `[y/N]`，一併刪資料目錄；停用的相依仍算需要。曾解除的相依不帶回。
- `validate` 對壞欄位或壞元素只警告、exit 0（FR-135-04 的 validate 語意以此定案）。
- `list` 文字與 JSON **不標示**自動帶入：**撤回 FR-135-06**；AC-135-01、06 的「標註／可查得」改為 `installed_plugins.json` 記 `auto: true`。
- 同名異來源：FR-063-16 仍在時，該相依列為 `left out` 並說明原因。
