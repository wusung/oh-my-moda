# REQ-322：`/permissions add` 與「不再詢問」寫入本機層設定檔

**狀態：** 待 PM 裁決（2026-12-23）。**任務：** D-230（PM 裁決補條文，可獨立 PR，與沙箱無關）。
**來源：** D-226 交接單重現與 PM 裁決（backlog 7a2d6ffa3）；https://code.claude.com/docs/en/permissions （2026-12-23）。
**相關：** REQ-116（`/permissions` 規則驗證）、REQ-316（核准畫面「不再詢問」）、REQ-153（權限規則）、REQ-292（設定層級）、REQ-073 FR-073-12（`/sandbox` 也寫 `.claude/settings.local.json`）。

# 功能描述
`/permissions add`／`remove` 與互動核准的「不再詢問」把規則寫入專案的**本機層、不受版控**設定檔，不寫進會被 commit 的 `ommd.json` 或 `.claude/settings.json`。

# 使用者故事
作為使用者，我在某專案按「不再詢問」或用 `/permissions add`，希望這個個人選擇留在本機、不被 commit 進團隊共用的設定。

# 現況（ommd，讀碼＋實測 2026-12-23，#716 建置）
- `crates/oh-my-moda-config/src/permission_rules.rs` 的 `writable_settings_path()` 順序：`$OMMD_SETTINGS_FILE → ./ommd.json → ./.claude/settings.json → …yaml/yml → ~/.ommd/settings.json`。
- `/permissions add`（`slash_commands.rs::handle_permissions`）寫入此結果。互動 pty 實測：
  - 專案根有 `ommd.json`（版控檔）→ 規則**寫進專案 `ommd.json`**。
  - 專案無設定檔 → 寫進 **`~/.ommd/settings.json`**（使用者層），不是本機層。
- ommd 已有本機層 `.claude/settings.local.json`（`settings.rs` 層級、`/output-style`、`/sandbox` FR-073-12 都寫此檔）。

# Claude Code 行為（官方文件 permissions.md）
- 「不再詢問」的永久核准（如 Bash 命令、WebFetch 網域）存到專案根的 **`.claude/settings.local.json`**（本機、gitignore）。
- `/permissions` 對話列出規則與來源檔；在對話中新增的規則同樣落在本機層，不寫版控的 `settings.json`。

# 功能需求
- **FR-322-01 預設寫入本機層：** `/permissions add`／`remove` 與「不再詢問」的永久核准，預設寫入專案的 **`.claude/settings.local.json`**（本機層、REQ-292），不寫 `ommd.json`、`.claude/settings.json` 等會被版控的檔。檔案或 `.claude/` 不存在時建立（目錄 0700、檔案 0600）。
- **FR-322-02 不污染版控檔：** 即使專案已有 `ommd.json` 或 `.claude/settings.json`，也不得把新規則寫進去（修正現行 `writable_settings_path()` 優先選 `ommd.json` 的行為）。`$OMMD_SETTINGS_FILE` 明確指定時以它為準（使用者自選，視為 opt-out）。
- **FR-322-03 gitignore：** 比照 CC，確保 `.claude/settings.local.json` 不進版控——若專案有 `.gitignore` 而未含此檔，寫入時補一行；無法補時仍寫檔並於訊息提醒該檔屬本機、建議加入 `.gitignore`。
- **FR-322-04 無專案情境：** 不在任何專案（或無法定位專案根）時，可寫使用者層 `~/.ommd/settings.json`（PM 裁決接受）。此時訊息說明寫入的是使用者層。
- **FR-322-05 顯示：** `/permissions list` 與 add/remove 的成功訊息顯示實際寫入的檔案路徑（現行已顯示，維持），使使用者知道規則落在本機層或使用者層。
- **FR-322-06 範圍：** 僅改寫入位置；規則驗證（REQ-116）、生效層級與合併（REQ-153、REQ-292）、`--print "/permissions"` 唯讀顯示（REQ-013）不變。與沙箱是否啟用無關。

# 非功能需求
- NFR-322-01：寫入以原子改名進行，既有檔其他鍵保留。
- NFR-322-02：路徑與訊息不含規則以外的機敏內容。

# 驗收標準
隔離 HOME、假金鑰、暫存專案（git init）。互動以 pty、`-p` 不適用（`/permissions add` 為互動命令）。

- AC-322-01（FR-01、02）：專案根有 `ommd.json`（內容 `{}`）→ `/permissions add deny Bash(rm -rf *)` → 規則寫進 **`.claude/settings.local.json`**；`ommd.json` **不變**。
- AC-322-02（FR-01）：專案無任何設定檔 → 同一命令 → 建立 `.claude/settings.local.json`（0600）並寫入；不建立 `ommd.json`、`.claude/settings.json`。
- AC-322-03（FR-02）：專案有 `.claude/settings.json`（版控）但無 local → 規則寫進 `.claude/settings.local.json`，`.claude/settings.json` 不變。
- AC-322-04（FR-03）：專案有 `.gitignore` 未含 `.claude/settings.local.json` → 寫入後 `.gitignore` 含該行；`git status` 不顯示該設定檔為待提交。
- AC-322-05（FR-04）：在非 git、無法定位專案根處 → 寫 `~/.ommd/settings.json`，訊息說明為使用者層。
- AC-322-06（FR-02）：`OMMD_SETTINGS_FILE=<某檔>` → 寫入該檔（使用者 opt-out），不改預設。
- AC-322-07（FR-06）：寫入後下次啟動規則生效（REQ-153）；`remove` 從 `.claude/settings.local.json` 移除；`ommd.json` 內既有規則不被本命令刪改。

> **PM 裁決（2026-12-31，D-230）：** 與 REQ-316（FR-316-15、17、OQ-5）衝突處依 REQ-316，以下覆蓋上列條文：AC-322-04 改為使用全域忽略，不改專案 `.gitignore`；AC-322-05 改為非 git 時寫 cwd 的本機層；不要求原子改名（既有檔與沙箱佔位檔原地寫入）。`remove` 找不到舊 `ommd.json` 的規則時，提示查 `/permissions list`。

# 與 Claude Code 的差異（待 PM 裁決）
| OQ | 項目 | 說明與建議 |
|---|---|---|
| OQ-1 | 本機層檔名 | PM 允許自定。**建議 `.claude/settings.local.json`**：與 CC 一致、且 ommd 既有本機層就是此檔（`/output-style`、`/sandbox` 都寫它），不新增概念。若偏好 ommd 原生命名可用 `ommd.local.json`，但需同步設定層級解析；不建議。 |
| OQ-2 | 自動補 `.gitignore` | CC 文件未明述 ommd 是否主動改 `.gitignore`。**建議**主動補一行並提示；不想動使用者檔時至少提示，交 PM 定。 |

# 不在範圍
規則語法與驗證（REQ-116）、核准畫面互動（REQ-316）、`--permission-mode`、managed／`--settings` 層（本功能只決定「使用者互動新增的規則」落在哪個可寫檔）。

# 變更紀錄
- 2026-12-23：初版。D-230 重現（`/permissions add` 寫進版控的 `ommd.json`，或無專案時寫使用者層）＋ PM 裁決（對標 CC 寫本機 gitignore 層）。建議本機層檔為 `.claude/settings.local.json`（OQ-1）。
