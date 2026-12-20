# REQ-286：互動選單命令 `/effort` `/mcp` `/plugin` `/model` `/config`（共用選單元件）

**狀態：** 草案（2026-12-20，SA；backlog SA-304，P2，依賴 SA-303／REQ-285；PM 1bed54ae0）

## 功能描述
互動模式提供一個共用的選單元件（↑↓ 移動、Enter 選取、Esc 取消），並以它實作五個命令的無參數互動介面：`/effort`、`/mcp`、`/plugin`、`/model`、`/config`。各命令的語意已有 REQ 者**引用不重寫**，本 REQ 只定義選單互動與既有 REQ 未涵蓋的部分。

| 命令 | 既有規格 | 本 REQ 補的部分 |
|---|---|---|
| `/effort` | REQ-086（FR-086-02：無參數開滑桿；`s`＝本會話、`Enter`＝存為預設） | 用共用選單元件呈現滑桿；無其他語意改動 |
| `/plugin` | REQ-063（plugin 子命令群組；SA-083 是 CLI 子命令，非互動選單）、REQ-146（`Built-in` 分頁） | 無參數開 plugin 選單（分頁＋清單）；有子命令時直接執行 |
| `/config` | REQ-003 只寫「顯示當前配置」 | 互動設定面板＋`/config key=value`＋`/settings` 別名 |
| `/mcp` | 無（REQ-066 是 `ommd mcp` CLI 子命令） | 新寫：server 清單選單與 `reconnect／enable／disable` |
| `/model` | 無互動選單 | 新寫：清單來自 moda 端點的模型選單 |

## 現況（ommd）
互動模式沒有 `/effort`、`/mcp`、`/plugin` 命令；`/model`、`/config` 沒有可選取的選單（`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-135-prereq-pm.md` Lead 實查）。輸入層為 cooked mode，收不到 ↑↓／Esc，須先完成 REQ-285。

## Claude Code 行為（來源）
https://code.claude.com/docs/en/commands（2026-12-20 擷取，逐字）：
- `/config [key=value ...]`：「Open the Settings interface to adjust preferences. Pass `key=value` pairs to set a setting directly, for example `/config verbose=true`, `/config theme=dark`, or `/config model=sonnet`. That form also works in non-interactive mode (`-p`)… Run `/config --help` to list the keys it accepts. Alias: `/settings`」
- `/effort [level|auto|status|ultracode [on|off]]`：「Set the effort level: `low` to `xhigh`, `max`, or `auto`; `status` prints it…」
- `/mcp [(reconnect|enable|disable) (<server>|all)]`：「Manage MCP server connections and OAuth authentication. Run with no argument to open the interactive list, or pass `reconnect`, `enable`, or `disable` with a server name or `all` to change connection state without opening it… In non-interactive mode (`-p`), `/mcp` with no argument prints a text summary of server status」
- `/model [model]`：「Switch the AI model and save it as your default for new sessions. For models that support it, use left/right arrows to adjust effort level. With no argument, opens a picker; press `s` on a row to switch for the current session only…」
- `/plugin [subcommand]`：「Run with no argument to open the plugin menu, or pass a subcommand such as `list`, `install`, `enable`, or `disable` to act directly.」

https://code.claude.com/docs/en/interactive-mode（2026-12-20 擷取）：`Esc`「When a dialog is open, `Esc` closes the dialog.」

## 使用者故事
作為互動模式使用者，我希望輸入 `/model`、`/effort` 等命令時出現可用方向鍵選取的清單，不必記住確切名稱，選錯也能按 Esc 離開不改任何設定。

## 功能需求 (FR)

### 共用選單元件
- FR-286-01：提供單一選單元件，五個命令共用（不得各自實作）。顯示：標題、選項清單（目前項目以 `❯` 或反白標示）、底部按鍵提示列。
- FR-286-02：按鍵：`↑`／`↓`（及 `Ctrl+P`／`Ctrl+N`）移動，到頂／底不循環；`Enter` 選取；`Esc` 取消並回到輸入提示，**不改任何狀態**；`Ctrl+C` 等同 Esc。選單可選擇性支援 `←`／`→`（`/model` 調 effort）與單字母熱鍵（`s`＝僅本會話），由各命令宣告。
- FR-286-03：開啟時游標預設停在目前生效的值；目前值以 `✔` 或 `(current)` 標示。
- FR-286-04：選項數超過可視高度時捲動；選單關閉後清除選單畫面，只留一行結果摘要（如 `Set model to <id>`），取消時印 `Cancelled` 類訊息或不留痕跡（擇一，Lead 定，全命令一致）。
- FR-286-05：模型回應中輸入這些命令時，依 REQ-003 佇列語意於回合結束後開啟選單。
- FR-286-06：stdin 非 TTY 或 `-p` 模式不開選單：有參數者直接執行；無參數者印文字摘要（`/mcp` 對標 CC）或明確錯誤，不得卡住等待輸入。

### `/effort`
- FR-286-10：語意依 REQ-086 FR-086-02（`/effort <level>` 直接設定；無參數開滑桿：`s`＝本會話、`Enter`＝存為預設）。滑桿以共用元件呈現（`←`／`→` 或 `↑`／`↓` 調整皆可），等級清單與預設依 REQ-086。

### `/mcp`
- FR-286-20：無參數開 MCP server 清單：每列顯示 server 名稱、來源 scope、狀態（connected／failed／needs auth／disabled）。Enter 進入該 server 的動作子選單：Reconnect、Enable／Disable（依目前狀態）、（needs auth 時）Authenticate。
- FR-286-21：`/mcp reconnect|enable|disable <server>|all` 不開選單直接執行，印結果；server 不存在時明確報錯。
- FR-286-22：`-p` 模式 `/mcp` 無參數印文字狀態摘要。
- FR-286-23：`/mcp`（FR-286-20～22 與 AC-286-08）在 D-036（MCP stdio transport）驗收 PASS 後才實作；在此之前不註冊 `/mcp`、不上空殼（PM 2026-12-20，OQ-3）。SA-304 可先交付其餘四個命令與共用元件。

### `/plugin`
- FR-286-30：無參數開 plugin 選單：分頁（至少 `Installed`、`Built-in`（REQ-146）），`←`／`→` 或 `Tab` 切換分頁；Enter 進入該 plugin 的動作（Enable／Disable／Uninstall，依 REQ-063 已定義的能力）。
- FR-286-31：`/plugin <subcommand> ...` 直接執行，語意依 REQ-063（與 `ommd plugin` CLI 子命令共用邏輯）。

### `/model`
- FR-286-40：無參數開模型選單，清單**來自 moda 端點**（`/v1/models`，與現行 `--model` 驗證同一來源）；moda 所有模型皆可選（moda 平台例外，PM 既有原則）。端點不可達時明確報錯並列出目前模型，不得用寫死清單。
- FR-286-41：`Enter`＝切換並存為新會話預設；`s`＝僅本會話切換（對標 CC）。`/model <id>` 直接切換並存為預設；id 不在清單時明確報錯。
- FR-286-42：模型支援 effort 時，選單列可用 `←`／`→` 調整該模型的 effort（語意依 REQ-086）。
- FR-286-43：切換觸發 REQ-141（PreModelSwitch／PostModelSwitch hooks；REQ-149 已併入）若已實作。

### `/config`
- FR-286-50：補 REQ-003「只寫顯示」的缺口：無參數開設定面板，一期只列 CC Config 分頁中 ommd 已有 settings 欄位支援的設定（清單由 Lead 依現有設定欄位對照 CC Config 分頁定）；ommd 不支援的設定不顯示，不放無作用的開關（PM 2026-12-20，OQ-1），布林值 Enter 切換、列舉值 Enter 開子選單；變更寫入使用者 settings。
- FR-286-51：`/config key=value [key=value ...]` 直接設定，互動與 `-p` 皆可；未知 key 或值型別錯誤時明確報錯並不寫入。`/config --help` 列出可接受的 key。
- FR-286-52：`/settings` 為 `/config` 別名。

## 非功能需求 (NFR)
- NFR-286-01：模組化：選單元件獨立模組；每個命令一個檔，登記在斜線命令清單（依字母序一行一筆）。
- NFR-286-02：選單開啟／關閉不得破壞終端狀態（依 REQ-285 FR-285-08）；選單中 panic 亦還原終端。
- NFR-286-03：`cargo test --workspace` 全綠；選單元件按鍵邏輯有不經 PTY 的單元測試。

## 驗收條件（可測試；PTY 黑箱＋假 moda 端點）
- AC-286-01（共用元件）：任一選單中 `↓`、`↓`、`↑`、Enter → 選到第 2 項；到最後一項再 `↓` 仍停在最後一項。
- AC-286-02（Esc 不改狀態）：五個命令各自開選單、移動後按 Esc → 對應設定檔與 session 狀態未變（以 `/config` 或 settings 檔內容比對），回到輸入提示。
- AC-286-03（目前值）：`--effort high` 啟動後 `/effort` 選單游標停在 `high`；`/model` 選單游標停在目前模型並標示 current。
- AC-286-04（/model 清單來源）：假 moda 端點 `/v1/models` 回 3 個模型 → `/model` 選單恰列這 3 個；端點回 500 → 明確錯誤訊息，不出現寫死的模型名。
- AC-286-05（/model s vs Enter）：在第 2 項按 `s` → 本會話下一請求使用該模型，user settings 檔未變；另一次按 Enter → settings 檔的預設模型改為該模型。
- AC-286-06（/model 直接參數）：`/model <不存在 id>` → 明確錯誤，模型不變。
- AC-286-07（/effort）：`/effort` 選單選 `low` 按 `s` → 下一請求 effort 為 low、settings 未寫入；Enter → `effortLevel` 寫入 settings（依 REQ-086 AC）。
- AC-286-08（/mcp；D-036 驗收 PASS 後才驗，見 FR-286-23）：設定 2 個 MCP server（其一指令不存在）→ `/mcp` 清單列出 2 列並顯示各自狀態；`/mcp disable <名>` 不開選單、印結果；`/mcp reconnect no-such` → 明確錯誤。`ommd -p '/mcp'` 印文字摘要、exit 0。
- AC-286-09（/plugin）：`/plugin` 開選單含 `Installed` 與 `Built-in` 分頁，Tab 可切換；`/plugin list` 不開選單直接列出（與 `ommd plugin list` 同內容）。
- AC-286-10（/config）：`/config verbose=true` → settings 中 verbose 為 true，`ommd -p '/config verbose=false'` 同樣生效；`/config nosuchkey=1` → 明確錯誤、settings 未變；`/settings` 開與 `/config` 相同的面板；面板中切換一個布林設定後 settings 檔對應改變。
- AC-286-11（非 TTY）：`printf '/model\n' | ommd` 不卡住，輸出目前模型或明確錯誤後繼續。

## 相依
- REQ-285（SA-303，raw-mode 輸入層；硬相依）。
- REQ-086（`/effort` 語意）、REQ-063（`/plugin` 子命令語意）、REQ-146（Built-in 分頁）、REQ-003（斜線命令與佇列、`/config` 原條目）。
- REQ-005／D-036（MCP 連線；`/mcp` 動作實際生效所需）、REQ-141（模型切換 hooks，選用）。
- moda 端點 `/v1/models`（`/model` 清單）。

## 建議里程碑
M2：REQ-285 合入後。

## 優先序與規模
P2／L（共用元件＋五個命令；可由 Lead 拆成「元件＋/model＋/effort」與「/config＋/mcp＋/plugin」兩批）。

## 依賴關係圖（Mermaid）
```mermaid
graph LR
  REQ-285[REQ-285 raw-mode 輸入 SA-303] --> REQ-286[REQ-286 互動選單 SA-304]
  REQ-086[REQ-086 effort] --> REQ-286
  REQ-063[REQ-063 plugin] --> REQ-286
  REQ-146[REQ-146 Built-in 分頁] --> REQ-286
  REQ-003[REQ-003 斜線命令] --> REQ-286
  REQ-005[REQ-005 及 D-036 MCP] -.-> REQ-286
  REQ-286 --> REQ-126[REQ-126 Tab 補全與選單 Enter SA-135]
```

## 開放問題（待裁決）
- OQ-1（已裁決，PM 2026-12-20）：`/config` 一期只列 CC Config 分頁中 ommd 已有 settings 欄位支援的設定；不支援的不顯示、不放無作用開關。CC 的 Status／Usage 等其他分頁不在本 REQ。已反映於 FR-286-50。
- OQ-2（Lead）：選單取消時是否留一行訊息（FR-286-04）、選單渲染方式（inline 重繪 vs alternate screen）。
- OQ-3（已裁決，PM 2026-12-20）：`/mcp` 等 D-036 驗收 PASS 後再做，不先上空殼。已反映於 FR-286-23。

### Lead 裁決（2026-12-20）
- **OQ-2 取消訊息：留一行**，全命令一致：選單清除後印一行暗色 `<命令> cancelled`（例：`/model cancelled`），不改任何設定；選取確認時印 FR-286-04 的結果摘要一行。理由：取消也留痕跡，使用者與 pty 測試都能確認選單已關且無副作用。
- **OQ-2 渲染：inline 重繪，不用 alternate screen**。選單畫在輸入列下方，以 crossterm 游標上移＋清行重繪，關閉時清除選單區；與 render.rs「無 TUI 框架、保留 scrollback」一致，也與 REQ-285 的 raw-mode 行編輯器共用同一套終端控制。選單元件放新模組（例：`cli/src/menu/`），各命令只提供選項與套用動作。
- 派工依 PM 建議分兩批：第一批選單元件＋`/model`＋`/effort`；第二批 `/config`＋`/plugin`＋`/mcp`（`/mcp` 待 D-036 驗收 PASS）。兩批都在 SA-303（REQ-285）合入後派。

## 變更紀錄
- 2026-12-20：初版（依 PM backlog 1bed54ae0、/home/ubuntu/Workspace/oh-my-moda/handoff/SA-135-prereq-pm.md）。
- 2026-12-20：PM 採用（backlog 51d2b8046，SA-304）；OQ-1、OQ-3 已裁決（FR-286-23、FR-286-50、AC-286-08 修訂）；模型切換 hooks 改只引 REQ-141（REQ-149 已併入）。
