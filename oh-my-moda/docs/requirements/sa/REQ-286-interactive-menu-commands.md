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
- FR-286-02：按鍵：`↑`／`↓`（及 `Ctrl+P`／`Ctrl+N`）移動，到頂／底**循環**；`Enter` 選取；`Esc` 取消並回到輸入提示，**不改任何狀態**；`Ctrl+C` 第一次只提示 `ctrl+c again to close`，時限內第二次才關閉（照 CC，PM 2027-01-01）。已有對話時在 `/model` 選別的模型，照 CC 先確認再切換。選單可選擇性支援 `←`／`→`（`/model` 調 effort）與單字母熱鍵（`s`＝僅本會話），由各命令宣告。
- FR-286-03：開啟時游標預設停在目前生效的值；目前值以 `✔` 或 `(current)` 標示。
- FR-286-04：選項數超過可視高度時捲動；選單關閉後清除選單畫面，只留一行結果摘要（如 `Set model to <id>`），取消時印 `Cancelled` 類訊息或不留痕跡（擇一，Lead 定，全命令一致）。
- FR-286-05：模型回應中輸入這些命令時，依 REQ-003 佇列語意於回合結束後開啟選單。（已知與 CC 不同：CC 立刻開啟、回應同時繼續。本期維持，因回合中換模型須另行處理執行中的迴圈；列為缺口，PM 2027-01-01。）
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

## `/mcp` 停用、檢視頁與 `/plugin` 文案（sa 2026-12-31，CC 2.1.358 實測）

實測輸出：`/home/ubuntu/Workspace/ommd-sandbox/sa-tmp/r286/out/cc.txt`、`cc2.txt`、`cc3.txt`。文件：https://code.claude.com/docs/en/mcp#disable-a-server-without-removing-it 。畫面文字照 CC 英文原文。

### 停用的儲存與 scope

- FR-286-24：停用狀態按專案記在使用者層狀態檔的 `projects[<專案目錄>].disabledMcpServers`（名稱清單；CC 為 `~/.claude.json`，ommd 用對應的狀態檔）。使用者、local、`.mcp.json`、外掛的 server 都記在同一清單；不改 server 定義檔與 `.mcp.json`，不寫專案內的設定檔。啟用時從清單移除。其他專案不受影響。
- FR-286-25：清單內的 server 不連線，清單畫面仍列出並標 `◯`。與 `disabledMcpjsonServers`（`.mcp.json` 核准）是兩回事：後者拒絕的 server 不能用本功能啟用。重啟後保持；`-p` 同樣不連線〔文，未實測〕。
- FR-286-26：命令訊息：

  | 情形 | 訊息 |
  |---|---|
  | 停用／啟用成功 | `Turned off MCP server "<名>"`／`Turned on MCP server "<名>"` |
  | 已是該狀態 | `MCP server "<名>" is already off`／`is already on` |
  | 名稱不存在 | `MCP server "<名>" not found` |
  | `disable all` | `Turned off <N> MCP servers` |
  | `enable all` 且沒有停用者 | `All MCP servers are already on` |
  | `reconnect` | `Reconnected to <名>`／`Couldn't reconnect to <名>` |

### 清單與檢視頁

- FR-286-27：清單標題 `MCP servers`、`<N> servers`；依來源分組 `Project MCPs (<路徑>)`、`Local MCPs (<狀態檔> [project: <目錄>])`、`User MCPs (<狀態檔>)`。列：`✔ <名>   <n> tool(s)`、`✘ <名>`（失敗）、`◯ <名>`（停用）。底列 `↑/↓ to navigate · enter to view · esc to close`。
- FR-286-28：檢視頁第一列名稱、第二列 `MCP server`，欄位與動作依狀態：

  | 狀態 | 欄位 | 動作 |
  |---|---|---|
  | `✔ connected` | `Status`、`Command`（或 URL）、`Config location`、`Capabilities` | `View tools`、`Reconnect`、`Disable in this project`、`Back` |
  | `✘ failed` | `Status`、`Issue`（錯誤原因）、`Log`、`Command`、`Config location` | `Reconnect`、`Disable in this project`、`Back` |
  | `◯ disabled` | `Status`、`Command`、`Config location` | `Enable`、`Back` |

  `Disable in this project` 執行後回清單。`View tools` 進入 `Tools for <名>` 清單，`Esc` 返回。需認證（HTTP／OAuth）的畫面未實測。

### `/plugin` 選單與文案

- FR-286-32：分頁列 `Plugins  Discover   Installed   Built-in   Marketplaces   Errors`。`Installed` 同時列外掛與 MCP server，分 `Needs attention`、`Project`、`Local`、`User` 群組，另有 `All <N> built-in plugins →`、`Show disabled (<n>)`。底列 `↑/↓ to navigate · ←/→ to switch · space to toggle · f to favorite · / to search · enter to select · esc to close`。ommd 沒有的分頁與功能（favorite、directory）不列出。
- PM 2026-12-31 分批：SA-304 批次 D 只列外掛（分組相同）；`Installed` 分頁的 MCP server 列另為批次 H（D、E 之後，沿用 E 的檢視頁），不是刪除該要求。安裝詳細頁（FR-286-34）只列 ommd 已支援的 scope，`project`／`local` 隨 SA-324 加入。
- FR-286-33：已安裝外掛詳細頁：名稱、`Status:`、`Marketplace:`、`Scope:`、`Version:`、描述、`Installed components:`；動作 `Enable plugin`／`Disable plugin`、`Update now`、`Uninstall`、`Back to plugin list`（CC 另有 `Add to favorites`、`Mark for update`）。
- FR-286-34：安裝詳細頁：名稱、`Marketplace:`、描述、`Will install:`、信任警告（`⚠ Plugins can run code on your computer…`），選項 `Install for you (user scope)`、`Install for all collaborators on this repository (project scope)`、`Install for you, in this repo only (local scope)`、`Not now`。
- FR-286-35：子命令訊息：`enable`、`disable`、`uninstall` 成功時開 `Installed` 分頁並顯示 `✔ Turned on <名>.`／`✔ Turned off <名>.`／`✔ Uninstalled <名>.` 接 `Applies when you close this menu.`，關閉選單時套用（等同 `/reload-plugins`）。已停用再停用：開詳細頁顯示 `✘ Couldn't disable: Plugin "<id>" is already disabled`。未安裝：不開選單，印 `Plugin "<名>" isn't installed in this project`。`list`：`Installed plugins:` 後每列 `• <id> (v<版本>, <scope>) ✔ on`。

### 驗收條件

- AC-286-12（FR-286-24、25）：`/mcp disable usrv` → 狀態檔該專案的 `disabledMcpServers` 含 `usrv`，使用者 server 定義與專案檔案未變；重啟後不連線、清單標 `◯`；另一個目錄啟動仍連線。`/mcp enable usrv` → 清單移除。
- AC-286-13（FR-286-24）：`.mcp.json` 的 server 停用後，`.mcp.json` 內容不變。
- AC-286-14（FR-286-26）：依表逐一執行，訊息相同；`disable nosuch` 不寫狀態檔。
- AC-286-15（FR-286-28）：連線、失敗、停用三種 server 的檢視頁欄位與動作如表；停用頁沒有 `Reconnect`。
- AC-286-16（FR-286-33）：外掛詳細頁選 `Disable plugin` 後清單顯示停用；對照：`Back to plugin list` 不改狀態。
- AC-286-17（FR-286-34）：安裝頁選 `Not now` → 沒有安裝。
- AC-286-18（FR-286-35）：`/plugin disable <id>` 兩次，第二次顯示 already disabled；`/plugin enable nosuch@m` 只印未安裝訊息、不開選單。

## 非功能需求 (NFR)
- NFR-286-01：模組化：選單元件獨立模組；每個命令一個檔，登記在斜線命令清單（依字母序一行一筆）。
- NFR-286-02：選單開啟／關閉不得破壞終端狀態（依 REQ-285 FR-285-08）；選單中 panic 亦還原終端。
- NFR-286-03：`cargo test --workspace` 全綠；選單元件按鍵邏輯有不經 PTY 的單元測試。

## 驗收條件（可測試；PTY 黑箱＋假 moda 端點）
- AC-286-01（共用元件）：任一選單中 `↓`、`↓`、`↑`、Enter → 選到第 2 項；到最後一項再 `↓` 回到第一項；按一次 `Ctrl+C` 選單仍開著，兩次才關閉。
- AC-286-02（Esc 不改狀態）：五個命令各自開選單、移動後按 Esc → 對應設定檔與 session 狀態未變（以 `/config` 或 settings 檔內容比對），回到輸入提示。
- AC-286-03（目前值）：`--effort high` 啟動後 `/effort` 選單游標停在 `high`；`/model` 選單游標停在目前模型並標示 current。
- AC-286-04（/model 清單來源）：假 moda 端點 `/v1/models` 回 3 個模型 → `/model` 選單恰列這 3 個；端點回 500 → 明確錯誤訊息，不出現寫死的模型名。
- AC-286-05（/model s vs Enter）：在第 2 項按 `s` → 本會話下一請求使用該模型，user settings 檔未變；另一次按 Enter → settings 檔的預設模型改為該模型。
- AC-286-06（/model 直接參數）：`/model <不存在 id>` → 明確錯誤，模型不變。
- AC-286-07（/effort）：`/effort` 選單選 `low` 按 `s` → 下一請求 effort 為 low、settings 未寫入；Enter → `effortLevel` 寫入 settings（依 REQ-086 AC）。
- AC-286-08（/mcp；D-036 驗收 PASS 後才驗，見 FR-286-23）：設定 2 個 MCP server（其一指令不存在）→ `/mcp` 清單列出 2 列並顯示各自狀態；`/mcp disable <名>` 不開選單、印結果；`/mcp reconnect no-such` → 明確錯誤。`ommd -p '/mcp'` 印文字摘要、exit 0。
- AC-286-09（/plugin）：`/plugin` 開選單含 `Installed` 與 `Built-in` 分頁，Tab 可切換；`/plugin list` 不開選單直接列出（與 `ommd plugin list` 同內容）。
- AC-286-10（/config）：`/config turnDuration=false` → settings 的 `showTurnDuration` 為 false，`ommd -p '/config turnDuration=true'` 同樣生效；`/config nosuchkey=1` → 明確錯誤、settings 未變；有效與無效的 `key=value` 混合時照 CC 逐一處理（有效者寫入、無效者報錯）；`/settings` 開與 `/config` 相同的面板；面板中切換一個布林設定後 settings 檔對應改變。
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
- 2026-12-31：補 `/mcp` 停用儲存與 scope、檢視頁、`/plugin` 選單文案與 AC-286-12～18（sa，CC 2.1.358 實測）。
