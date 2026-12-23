# 功能說明
**狀態：** 2026-12-24 SA 巡檢修訂，增列 FR-078-09～13、AC-078-08～14，PM 已採用（fd41b3b76）。

Claude Code 支援使用者自訂快捷鍵：`/keybindings` 會建立/開啟 `~/.claude/keybindings.json`，以「context + key → action」的 JSON 結構覆寫或解除綁定任何可重綁動作（建立、套用、即時生效、可驗證）。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/keybindings（2026-12 擷取）：
- 檔案位置：`~/.claude/keybindings.json`（`/keybindings` 指令建立/開啟）。JSON 結構：頂層 `bindings` 陣列；每個元素含 `context`（套用情境）與 `bindings`（按鍵→動作映射，`"ctrl+s": null` 解除綁定）。`$schema`、`$docs` 為可選。{: .doc}
- 變更自動偵測並套用，不需重啟 Claude Code。{: .doc}
- Contexts（部分）：`Global`、`Chat`、`Autocomplete`、`Settings`、`Confirmation`、`Tabs`、`PermissionPrompt`、`Help`、`Transcript`、`HistorySearch`、`Task`、`ThemePicker`、`Attachments`、`Footer`、`MessageSelector`、`DiffDialog`、`DiffPanel`、`ModelPicker`、`EffortSlider`、`Select`、`Plugin`、`AbovePrompt`、`AbovePromptInput`、`AbovePromptSelect`、`Pane`、`PaneField`、`Agents`、`Scroll`。{: .doc}
- Action 命名 `namespace:action`（如 `chat:submit`、`app:toggleTodos`）。部分動作只在特定 context 有效；`command:<name>` 可把任意 slash 指令綁到按鍵（如 `command:compact`）。{: .doc}
- 語法：修飾鍵 `ctrl|control`、`shift`、`alt|opt|option|meta`、`cmd|command|super|win`；以 `+` 連接；大小寫不敏感（`ctrl+K` ≡ `ctrl+k`）；綁定大寫字母要寫 `shift+k`；chords 以空白分隔（如 `ctrl+k ctrl+s`），相鄰按鍵間隔須在 3 秒內；特殊鍵 `escape|esc`、`enter|return`、`tab`、`space`、方向鍵、`pageup/pagedown`、`home/end`、`backspace/delete`、`wheelup/wheeldown`。{: .doc}
- 非拉丁鍵盤配置：在 US 實體鍵位上比對；`Ctrl+字母` 於 Kitty 協議終端機依實體位置匹配，否則依終端機送出的字元匹配。{: .doc}
- 解除綁定：值設 `null` 即可（含整組 chord）；要釋出 `ctrl+x` 前綴須逐 context 解除其下所有 chord。{: .doc}
- 保留鍵（不可改綁）：`Ctrl+C`、`Ctrl+D`、`Ctrl+M`、`Ctrl+[`、`Ctrl+I`、`Ctrl+H`、Caps Lock。{: .doc}
- 終端機衝突提示：`Ctrl+B`（tmux prefix）、`Ctrl+A`（screen）、`Ctrl+Z`（SIGTSTP）。{: .doc}
- 文字欄位（如對話框中的 Other 輸入框）聚焦時，無修飾鍵的可列印字元走文字輸入；Ctrl/Alt/Cmd 組合、非列印鍵、chord 第二擊仍觸發綁定。{: .doc}
- 與 vim 模式獨立運作：vim 處理文字輸入層，keybindings 處理元件層；vim 鍵不可由 keybindings 重映射（INSERT 模式雙鍵序列改用 `vimInsertModeRemaps`）。{: .doc}
- 驗證：啟動時（及 `--debug`）回報 JSON 錯誤、修飾鍵拼錯（如 `ctl+k`，整個綁定被忽略）、`+` 旁空白（被解析為 chord）、未知 context、未知 action、保留鍵衝突、同 context 重複綁定；未知 action 的綁定被跳過且預設綁定保留。{: .doc}

# 現況（2026-12-24 核對）
**設定檔能解析與驗證，但綁定不會影響任何按鍵。** 同一份設定檔（`ctrl+e` → `chat:externalEditor`、`ctrl+y` → `command:help`）的實測，輸出存於 `sa-tmp/patrol-1224/p1-cc.txt`、`p1-om.txt`：

| 操作 | CC 2.1.357 | ommd 0.10.0-rc.6 |
|---|---|---|
| 輸入 `abc` 後按 Ctrl+E | 執行 `$EDITOR` | 沒有反應 |
| 按 Ctrl+Y | 顯示 `/help` | 沒有反應 |

- 按鍵解析器 `KeyResolver`（`crates/oh-my-moda-config/src/settings/keybindings/resolver.rs`）沒有任何呼叫端（main，31adb4c63）。輸入列的按鍵寫死在 `crates/oh-my-moda-cli/src/bottom_bar/edit.rs`。
- `ommd keybindings` 卻回報 167 個有效綁定與 `changes apply without restart`，會誤導使用者。
- SA-098 驗收時，AC-078-01、03～07 都是 SKIP，AC-078-02 只驗了建檔（docs/acceptance/SA-098.md），因此沒有發現。
- 動作清單與文件的差異（`sa-tmp/patrol-1224/kbdiff.txt`）：文件的 150 個動作中，缺 `chat:increaseEffort`、`chat:decreaseEffort`。

# 使用者故事
作為習慣特定快捷鍵（或與終端機/tmux 衝突）的使用者，我希望能自訂或解除 Claude Code 的按鍵綁定，且錯誤設定能被明確告知，而不是靜默失效。

# 功能需求 (FR)
- FR-078-01：系統必須支援 `~/.claude/keybindings.json`，結構為 `{ bindings: [{ context, bindings }, …] }`，並支援 `$schema`、`$docs` 欄位。
- FR-078-02：系統必須提供 `/keybindings` 指令產生（或開啟）keybindings 檔。
- FR-078-03：系統必須實作文件列出的全部 Context 與其 `namespace:action` 動作（含 Chat、Confirmation、Select、Global 等），並支援 `command:<name>` 動態綁定 slash 指令。
- FR-078-04：綁定值為 `null` 時必須解除該按鍵的預設綁定；chord 前綴的釋出需依 context 逐一解除。
- FR-078-05：保留鍵（Ctrl+C/D/M/[/I/H、Caps Lock）不得被綁定，且設定包含它們時必須在驗證階段回報。
- FR-078-06：檔案熱載入：儲存後不需重啟即生效；語法/語意錯誤必須在 debug 輸出逐條列出（JSON 錯誤、修飾鍵拼錯、空格、未知 context/action、保留鍵、重複綁定），且不得使整個檔案失效——僅略過該 binding。
- FR-078-07：chords 以空白分隔、各擊間隔上限 3 秒；逾時則取消並顯示提示。
- FR-078-08：文字欄位聚焦時，無修飾鍵的可列印字元優先進入文字、不觸發綁定；Ctrl/Alt/Cmd 組合仍觸發。

- **FR-078-09 接上輸入：** 互動模式的輸入列、詢問、選單與檢視畫面，都必須把按鍵交給 `KeyResolver` 決定動作，不得另外寫死可重新綁定的按鍵。文字編輯鍵（Backspace、Ctrl+U、Ctrl+W、游標移動）不在綁定範圍，但使用者把該鍵綁到動作時，以綁定為準。非互動模式不讀取本檔。
- **FR-078-10 尚未支援的動作：** 動作所屬功能在 ommd 不存在時（例如 `voice:pushToTalk`、`pane:*`），名稱仍視為有效，不報未知動作。（ommd 自訂）
  - 其預設鍵不生效，按鍵照沒有綁定處理。
  - 使用者綁定它時，`ommd keybindings` 與 `/keybindings` 標示「尚未支援」。
  - 有效綁定數只計算實際會作用的綁定。
  - 每個動作是否支援只在一份清單中標示。新增功能的 PR 同時更新清單。
- **FR-078-11 補齊動作與預設鍵：**

  | Context | 動作 | 預設鍵 |
  |---|---|---|
  | `Chat` | `chat:increaseEffort` | Shift+Up、Ctrl+X =、Ctrl+X Ctrl+= |
  | `Chat` | `chat:decreaseEffort` | Shift+Down、Ctrl+X -、Ctrl+X Ctrl+-、Ctrl+X Ctrl+_ |
  | `Chat`（WSL） | `chat:imagePaste` | Ctrl+V 與 Alt+V |
  | `Chat`（啟用語音時） | `voice:pushToTalk` | Space |
  | `DiffDialog` | `scroll:fullPageUp` | Shift+Space、B |

  mod 專用的 `AbovePrompt*`、`Pane*` 預設鍵，等 ommd 支援 mod 時再補。
- **FR-078-12 `command:<name>`：** 效果等同送出 `/<name>`，適用內建命令、技能與自訂命令。命令不存在時顯示與輸入該命令相同的錯誤。
- **FR-078-13 舊名與相容：** `messageSelector:*` 五個舊名與 `diff:viewDetails` 視為對應的 `select:*` 動作。`MessageSelector`、`DiffDialog` 區塊內可綁定 `select:*`，只影響該清單。`Select` 的綁定也適用這兩個清單。

# 非功能需求 (NFR)
- NFR-078-01：綁定解析必須在按鍵路徑上 O(1)（雜湊索引），不得逐鍵掃描整個 JSON。
- NFR-078-02：keybindings 檔解析失敗不得使 CLI 無法啟動；退回預設綁定並記錄警告。
- NFR-078-03：自訂綁定的優先序必須明確：使用者檔案覆寫預設；文件化衝突（如保留鍵）一律以保留鍵為準。

# 驗收條件（可測試）
- AC-078-01：`~/.claude/keybindings.json` 綁定 `"ctrl+e": "chat:externalEditor"`（Chat context）後，按 Ctrl+E 開啟外部編輯器，不需重啟。
- AC-078-02：`"ctrl+s": null` 後 Ctrl+S 不再觸發 `chat:stash`。
- AC-078-03：chord `"ctrl+k ctrl+x": "app:toggleTodos"` 在 3 秒內連按兩段觸發；間隔超過 3 秒不觸發並顯示取消提示。
- AC-078-04：綁定 `"ctrl+c": "chat:submit"` 時啟動或 `/keybindings` 解析輸出含「reserved」警告，且實際 Ctrl+C 仍為中斷。
- AC-078-05：綁定含未知 context `"Ctx"` 時，該區塊被略過、其餘綁定生效、debug 輸出有對應錯誤。
- AC-078-06：`"ctl+k"` 這類拼錯修飾鍵的綁定被忽略且有警告；`"ctrl+ k"` 被解析為 chord 並警告。
- AC-078-07：在對話框的 Other 文字欄位聚焦時按 `y` 輸入字母 y，不觸發 `confirm:yes`；Ctrl+E 仍觸發其綁定。

- AC-078-08（FR-09）：以 PTY 執行上方「現況」的設定檔。輸入 `abc` 後按 Ctrl+E → `$EDITOR` 執行一次，存檔內容回到輸入列。按 Ctrl+Y → 顯示 `/help`。會話中改檔，把 Ctrl+Y 改綁 `command:status` → 不重啟即顯示 `/status`。
- AC-078-09（FR-04、09）：把 `chat:cycleMode` 改綁 Ctrl+Y，並把 `shift+tab` 設為 `null` → Ctrl+Y 切換權限模式，Shift+Tab 沒有作用。
- AC-078-10（FR-05、09）：綁定 `"ctrl+c": "chat:submit"` → 有 reserved 警告；輸入 `abc` 後按 Ctrl+C → 清空輸入，端點收到 0 個請求。
- AC-078-11（FR-10）：綁定 `"ctrl+y": "pane:close"` → 報告標示尚未支援，不報未知動作；按 Ctrl+Y 沒有作用也不當機。報告的有效綁定數等於清單中標示支援且有綁定者。
- AC-078-12（FR-11）：動作清單與預設鍵以文件表格為固定測試資料逐項比對；差異只能是 FR-078-10 標示尚未支援的項目。支援 effort 的模型上按 Shift+Up → effort 提高一級，下一次請求帶新值（依賴 REQ-086 的會話內切換）。
- AC-078-13（FR-13）：`Select` 區塊綁定 `"o": "select:accept"` → rewind 清單按 `o` 選取；改寫在 `MessageSelector` 區塊 → 只有該清單有效。沒有 rewind 清單時以單元測試驗證解析結果。
- AC-078-14（FR-07、09）：AC-078-03 的 chord 以 PTY 驗收：間隔 1 秒 → 觸發；間隔 3.5 秒 → 不觸發，顯示取消提示，第二擊依單鍵處理。
- **驗收方式：** AC-078-01～14 須以 PTY 送鍵或指定的單元測試驗收，不得以 `ommd keybindings` 的輸出代替，也不得以 SKIP 判定通過。

# 分批建議
| 批 | 內容 | 前置 |
|---|---|---|
| 1 | FR-078-09 的輸入列（`Global`、`Chat`、`Autocomplete`）、FR-078-10～12 | SA-303 |
| 2 | 詢問、選單與檢視畫面、FR-078-13 | SA-304，以及各畫面的功能 |

第 1 批合入前，`ommd keybindings` 與 `/keybindings` 應說明綁定尚未生效，不得顯示 `changes apply without restart`。這一項可單獨先修。

# 相依
- REQ-285（SA-303，逐鍵輸入）、REQ-286（SA-304，互動選單）。
- REQ-011-config-layers（檔案位置與讀取層級）。
- REQ-003-slash-commands（`/keybindings` 作為內建指令、`command:<name>` 綁定）。
- REQ-077-vim-mode（兩者獨立運作，需共同測試避免衝突）。
- REQ-076-statusline（可在狀態列顯示自訂綁定提示，非硬相依）。

# 建議里程碑
M2 — 對重度使用者價值高、實作風險低；建議與 vim 模式同批交付。

# 開放問題
- keybindings.json 是否支援專案層（`.claude/keybindings.json`）？文件僅示範使用者層；專案層會引入 repo 注入按鍵的風險，建議維持使用者層限定。
- 熱載入的偵測機制（inotify vs mtime 輪詢）對大量檔案的開銷？
- 是否提供 `--dump-keybindings`（列出全部 effective bindings）以利除錯？
