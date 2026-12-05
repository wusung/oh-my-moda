# 功能說明
Claude Code 2.1.335 起，互動式終端機為 `/model`、`/effort`、`/mcp`、`/advisor`、`/tui`、`/color` 六個 slash command 的參數提供 Tab 補全；並統一了這些選單連同 `/plugin`、`/config` 選單中的 Enter 語意：未以方向鍵選取任何列時，Enter 執行使用者輸入的文字；以方向鍵選到某一列時，Enter 執行該列。本 REQ 規範 ommd 互動模式中對應的補全與 Enter 行為。

# Claude Code 行為（來源）
Claude Code 2.1.335（2026-12-03）changelog，Added 節，逐字原文（行內 code 的空白已正規化）：

> Added Tab completion for /model, /effort, /mcp, /advisor, /tui and /color arguments; in these and the /plugin and /config menus, Enter runs what you typed unless you arrow to a row

【來源: https://code.claude.com/docs/en/changelog（2.1.335, 2026-12-03）】

補充脈絡（不改寫來源語意）：
- 來源未規範各命令的候選集合內容、Tab 的循環（cycling）vs 列表選擇行為、空輸入按 Tab 的行為、以及候選如何排序；這些列為開放問題，不自行發明。
- 來源未說明 `/plugin` 與 `/config` 是否也做參數 Tab 補全，僅說明它們共享 Enter 的「輸入文字 vs 選取列」語意。
- ommd 目前無 `/advisor`、`/tui`、`/color` 對應命令（以 README 總表為準）；這些命令若尚未存在，其補全隨該命令落地時一併實作，本 REQ 不強行新增命令本身。

# 使用者故事
作為以 ommd 互動模式工作的開發者，我希望輸入 `/model ` 後按 Tab 直接看到並補全可用模型，且在選單中按 Enter 的行為符合「有選取就用選取、沒選取就用我打的字」的直覺，以避免誤觸選單項導致意外切換設定。

# 功能需求 (FR)
- FR-126-01：互動模式中，`/model`、`/effort`、`/mcp`、`/advisor`、`/tui`、`/color` 的參數位置按 Tab 時，必須提供該參數的候選補全（候選集合至少涵蓋該命令的合法值；對來源未定義候選內容者見開放問題）。
- FR-126-02：候選補全不得憑空產生不存在的值；候選集合必須來自單一真相來源（例如模型清單之於 /model＝執行期模型來源，effort 等級之於 /effort＝固定列舉），不得另建第二份寫死清單。
- FR-126-03：在 `/model`、`/effort`、`/mcp`、`/advisor`、`/tui`、`/color`、`/plugin`、`/config` 的選單／提示中，未以 ↑/↓ 選取任何列時按 Enter，必須以使用者輸入的文字執行；以 ↑/↓ 選取某列後按 Enter，必須執行該列所代表的動作。
- FR-126-04：方向鍵選取狀態必須在每次按鍵後正確更新；選取狀態不得殘留（例如從選單切到純文字輸入後仍以舊選取覆寫輸入）。
- FR-126-05：`--disable-slash-commands` 生效時，Tab 補全與上述選單 Enter 語意一併停用（與命令本身一致）。
- FR-126-06：Tab 補全不得改變非補全情境下 Tab 的既有行為（若有），也不得破壞既有 slash command 解析。
- FR-126-07：對不支援補全的命令或位置，按 Tab 不得插入亂碼、不得中斷輸入狀態。

# 非功能需求
- NFR-126-01：候選計算不得阻塞輸入迴圈（目標 < 50 ms；以本機測量為準，來源未作保證，故為建議目標）。
- NFR-126-02：候選列表的產生必須是冪等的；連續按 Tab 的順序應穩定（不得每次亂序）。
- NFR-126-03：補全行為不得依賴網路以外的額外服務；模型清單等既有遠端來源沿用既有快取／錯誤處理路徑。

# 驗收條件（可測試）
- AC-126-01：以測試 fixture（固定模型清單）啟動，輸入 `/model <某前綴><Tab>`，顯示的候選恰為 fixture 中相符 id；選取或補全後命令列內容正確。
- AC-126-02：輸入 `/effort ` 後按 Tab，可得 `low/medium/high/xhigh/max` 中與前綴相符者；`/effort max<Enter>`（無選取）以 `max` 執行。
- AC-126-03：`/mcp ` 後 Tab 列出已設定的 MCP server 名稱（以測試設定檔）。
- AC-126-04：在 `/plugin`（或 `/config`）選單中：未移動選取列直接按 Enter → 以輸入文字執行；先以 ↓ 選到某列再按 Enter → 執行該列動作而非輸入文字。
- AC-126-05：`--disable-slash-commands` 下按 Tab 無任何補全或選單行為。
- AC-126-06：無候選或不支援的命令位置按 Tab → 不插入字元、輸入狀態不變。
- AC-126-07：`/advisor`、`/tui`、`/color` 在 ommd 尚未提供對應命令時，本 REQ 對該三命令無生效要求（隨命令落地驗收）；`/model`、`/effort`、`/mcp`、`/plugin`、`/config` 必須可驗收。

# 開放問題（待確認，不自行決定）
- `/advisor`、`/tui`、`/color` 在 ommd 的對應命令與候選集合為何？（ommd 目前無這些命令）
- 各命令的候選排序（使用頻率？字母序？來源回傳序？）與 Tab 連按是「循環」還是「展開列表」。
- 空輸入時按 Tab 的行為（列出全部候選？無動作？）。
- Tab 補全是否擴及其他 slash command（如 `/permissions`、`/mcp` 的子命令位置）？
- 與 REQ-078-keybindings 的 `Autocomplete` context 對應關係與優先序。
- Enter 的「選取列 vs 輸入文字」語意在非選單式提示中的適用邊界。

# 相依
- REQ-078-keybindings.md（輸入、補全相關 keybinding context）
- REQ-027-disable-slash-commands.md（FR-126-05）
- REQ-029-model.md、REQ-028-effort.md、REQ-005-mcp.md（候選來源）
- REQ-063-plugin-command.md（`/plugin` 選單語意）

# 建議里程碑
M2 — 與互動式 TUI 的 slash command、選單系統同批；不依賴遠端服務，可獨立於 plugin/marketplace 面單獨落地。
