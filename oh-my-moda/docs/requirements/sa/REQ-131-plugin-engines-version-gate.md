# 功能說明
Claude Code 2.1.323 起，`plugin.json` 新增 `engines["claude-code"]` 版本範圍欄位：超出所宣告範圍的外掛將不會被安裝、更新或載入；安裝與更新時會挑選符合當前 Claude Code 版本的最新版本。本 REQ 規範 ommd 對應的版本閘控行為。

# Claude Code 行為（來源）
Claude Code 2.1.323（2026-11-12）changelog，Added 節，逐字原文：

> Added `engines["claude-code"]` to `plugin.json` : plugins outside their stated Claude Code version range are not installed, updated or loaded, and install and update pick the newest version that fits

【來源: https://code.claude.com/docs/en/changelog（2.1.323, 2026-11-12）】

補充脈絡（不改寫來源語意）：
- 來源未規範範圍語法（semver 範圍種類、是否支援 prerelease）、缺少 `engines` 時的行為（推定為不限制，列為開放問題）、`engines` 不合法時的處理、以及「已安裝後 ommd 降版而落到範圍外」時的呈現；這些列為開放問題，不自行發明。
- 本 REQ 僅涵蓋版本範圍閘控；`claude plugin validate` 的 TypeScript hooks 型別檢查（同版本另一條 changelog）另案處理。

# 使用者故事
作為安裝外掛的 ommd 使用者，我希望外掛宣告其支援的 ommd 版本範圍時，ommd 自動略過不相容的版本、挑選相容的最新版，避免裝到一個會直接壞掉或無法載入的外掛版本，且不需要我先看懂 changelog 再手動挑選。

# 功能需求 (FR)
- FR-131-01：ommd 必須解析 `plugin.json` 的 `engines["claude-code"]` 欄位為版本範圍（缺少時視為無限制）。
- FR-131-02：`ommd plugin install` 必須只從宣告範圍包含目前 ommd 版本的外掛版本中，挑選最新相容版本；所有可用版本皆不相容時，安裝必須失敗並明確指出範圍與目前版本。
- FR-131-03：`ommd plugin update` 必須以相同規則選取更新目標：不得更新到超出範圍的版本；無相容的更新版本時回報「已是相容最新」。
- FR-131-04：工作階段啟動（或插件載入時點）必須檢查每個已安裝外掛的 `engines["claude-code"]`；範圍不含目前 ommd 版本者不得被載入，並須留下可見的原因（不可靜默略過）。
- FR-131-05：因版本範圍被拒絕安裝的版本不得被寫入安裝清單或註冊為已啟用。
- FR-131-06（PM 2027-01-01 修訂，照 CC）：`engines["claude-code"]` 值無法解析為版本範圍時，安裝與載入忽略該值，`plugin list` 附 Note；`validate` 對 `claude-code` 壞值報 error（結束碼 1）。只限 `engines`，`plugin.json` 整份壞掉照現行處理。
- FR-131-07：此閘控同時適用於 marketplace 安裝與 `/plugin install <git address>`（REQ-125）等 git 位址安裝路徑（若該路徑載入的版本可辨識）。

# 非功能需求
- NFR-131-01：範圍判定不得引入網路請求；版本比較為純本地計算。
- NFR-131-02：閘控導致的安裝／載入失敗訊息必須包含：外掛名稱、宣告範圍、目前 ommd 版本。
- NFR-131-03：無 `engines` 欄位的既有外掛不得受任何行為變化影響。
- **PM 裁決（2027-01-01）：** `engines["claude-code"]` 的比對對象是固定的 Claude Code 相容版本常數（現值 `2.1.358`，lead 維護），不是 ommd 自身版本；理由：CC 外掛普遍宣告 `>=2.1.0`，比 ommd 版本會全部裝不了。本檔 FR／AC 中的「目前 ommd 版本」一律改讀為該常數；失敗訊息同時列出相容版本與 ommd 版本。

# 驗收條件（可測試）
- AC-131-01：測試 marketplace 提供同一外掛兩個版本：A（`engines["claude-code"] >= 99.0.0`）與 B（`>= 0.0.0`）。在 ommd 現行版本下執行安裝，安裝到 B。
- AC-131-02：僅提供 A 時，安裝失敗；錯誤訊息含宣告範圍與目前版本；退出碼非零；外掛未被安裝。
- AC-131-03：先安裝 B，再將 ommd 降至 B 範圍外（以 fixture 版本注入），啟動工作階段：該外掛未被載入，且輸出可見的原因。
- AC-131-04：`engines["claude-code"]: "not-a-range"` 的外掛安裝 → 非零退出碼且不安裝。
- AC-131-05：無 `engines` 欄位的外掛：安裝、載入、更新行為與既有一致。
- AC-131-06：`update` 時 A 出現而 B 已最新相容且 A 不相容：更新不動作並回報已是相容最新，不升級到不相容版本。

# 開放問題（待確認，不自行決定）
- 版本範圍語法：採用 semver range（`^`、`~`、`>=`…）？是否含 prerelease 處理？是否允許完整版本相等？
- ommd 版本號是否與 Claude Code 對齊（如 `2.1.x`）以便範圍直接可比？還是需要版本映射層？
- 已安裝外掛因 ommd 降版而落到範圍外：維持安裝但不載入？或自動 `disable`？`plugin list` 如何標示？
- `--plugin-dir`／`--plugin-url`（REQ-044/045）單次載入是否套用範圍檢查？
- `/plugin install <git address>`（REQ-125）在無 marketplace 版本列表時，版本挑選邏輯為何（只檢查目標 ref 的單一版本）？
- 範圍檢查失敗是否寫入 `plugin list`／`plugin details` 的輸出欄位？
- marketplace 清單（`plugin search`/`list`）是否隱藏或標示不相容版本？

# 相依
- REQ-063-plugin-command.md（plugin install/update/load 路徑與 `plugin validate`）
- REQ-044-plugin-dir.md、REQ-045-plugin-url.md（單次載入路徑，見開放問題）
- REQ-125-plugin-install-git-address.md（git 位址安裝路徑）
- REQ-123-marketplace-auto-update-status.md（更新可見性呈現）

# 建議里程碑
M2 — 鎖定插件安裝正確性，建議隨 plugin 管理面（REQ-063）同批或緊隨其後。

## CC 2.1.358 實測（sa 2027-01-01；`docs/architecture/SA-140/`）

**閘控只作用在抓進快取的外掛（實測：git 來源）；直接讀本地資料夾的（本地 marketplace 路徑來源、`--plugin-dir`）一律照載，只附提示。** FR 須據此區分。

| 項目 | 結果 |
|---|---|
| 範圍語法 | npm semver：精確、`>= <`、`^`、`~`、`x`、`*`、空白交集、`||`、`-` 範圍；空字串視為不限 |
| prerelease | 版本 2.1.358：`>=2.1.358-beta` 通過、`>=2.1.359-0` 不通過 |
| 壞值（`garbage`、數字、陣列、null、`engines` 非物件） | 安裝與載入**忽略**，`plugin list` 附 `Note: Its Claude Code range "…" isn't a version range, so it's ignored`；`validate` 對 `claude-code` 壞值報 error（結束碼 1），`engines` 非物件只報 warning |
| 超範圍安裝 | 結束碼 1：`"p" was not installed: it needs Claude Code <範圍>, this is <版本>. Run `claude update`.` |
| 更新到不相容版 | 結束碼 0：`Skipped — p stays at 1.0.0. Version 2.0.0 needs …` |
| 已安裝後變超範圍 | 不載入（技能不出現）、回合照跑；`list` 為 `⚠ not loaded` 加 `Error:`；`details` 仍列元件 |
| 本地資料夾超範圍 | 安裝與載入照常，`Note: … loads anyway, because it's read from a local folder` |

- **與 PM／triage 預設不同：** 壞值 CC 是忽略，不是拒絕（FR-131-06 請對照）。
- 未測：多版本時挑最新相容版、managed 強制。
- **PM 裁決（2027-01-01）：照上表實測，取代與之衝突的 FR／AC。** (1) FR-131-06 撤回：壞值忽略並附 Note（這是相容性閘控，不是安全閘控）。(2) 閘控只擋抓進快取的外掛（git 來源）；本地資料夾與 `--plugin-dir` 照載附 Note。(3) 超範圍安裝 exit 1、更新 Skipped exit 0。(4) 比對對象仍是常數 `2.1.358`；訊息中的 `claude update` 改為升級 ommd 的說法。
