# 功能說明
`/copy [N]` 將最後一則（或第 N 新的）助手回應複製到剪貼簿；當回應含程式碼區塊或引用區塊時，彈出互動式選擇器，可選擇單一區塊或整則回應；選擇器內按 `w` 可將選取內容寫入檔案（供 SSH 環境使用）。

# Claude Code 行為（來源）
基於官方文件 commands（2026-12 擷取，原文摘錄）：
- `/copy [N]`：Copy the last assistant response to clipboard. Pass a number `N` to copy the Nth-latest response: `/copy 2` copies the second-to-last. When code blocks or blockquotes are present, shows an interactive picker to select individual blocks or the full response. Press `w` in the picker to write the selection to a file instead of the clipboard, which is useful over SSH。{: .doc}
- 可在回應進行中佇列執行（與其他指令相同的 queue 語義：Claude 回應完畢後執行）。{: .doc}
- 剪貼簿存取在 SSH/headless 環境常不可用——官方因此提供 `w`（寫入檔案）路徑。{: .doc}

# 使用者故事
作為終端機使用者，我想一鍵複製 Claude 剛才的回應（或其中某個程式碼區塊），免去滑鼠選取硬換行；在 SSH 主機上則能落成檔案再傳回本機。

# 功能需求 (FR)
- FR-095-01：`/copy` 無參數時複製最後一則助手回應；`/copy N`（N≥1）複製倒數第 N 則；N 超出範圍時報錯並說明可用則數。
- FR-095-02：回應含程式碼區塊或 blockquote 時，必須顯示互動式選擇器：可選擇單一區塊或整則回應；方向鍵導航、Enter 確認、Esc 取消。
- FR-095-03：選擇器中按 `w` 將目前選取寫入檔案（路徑由使用者輸入或預設於 cwd，需顯示最終路徑），用於 SSH/無剪貼簿環境。
- FR-095-04：剪貼簿寫入失敗（無 xclip/pbcopy/clip、SSH、headless）時，必須降級為提示改用 `w` 寫檔，不得靜默失敗或假裝成功。
- FR-095-05：複製內容為原始 Markdown（不含終端機硬換行/ANSI 色碼）；含程式碼區塊時保留 fence 語言標記。

# 非功能需求 (NFR)
- NFR-095-01：複製動作不得修改 transcript；N 的計數以「助手回應訊息」為單位（不含工具結果/系統訊息）。
- NFR-095-02：大型回應（>1 MiB）複製不得阻塞 UI 超過 100 ms（剪貼簿操作可背景化）。

# 驗收條件（可測試）
- AC-095-01：`/copy` 後剪貼簿內容等於最後一則助手訊息原文（含 Markdown 語法）。
- AC-095-02：`/copy 2` 複製倒數第二則；`/copy 99`（超出範圍）顯示錯誤且不改剪貼簿。
- AC-095-03：回應含兩個 code block 時，選擇器列出三個選項（區塊1、區塊2、整則）；選區塊1 → 剪貼簿為該區塊內容（不含 fence？——見開放問題，預設含 fence 內容、不含外層 fence 行）。
- AC-095-04：SSH 無剪貼簿環境下 `/copy` → 提示改用 `w`；按 `w` 輸入路徑 → 檔案建立且內容正確。
- AC-095-05：回應進行中輸入 `/copy` → 於回合結束後執行，複製的是剛完成的回應。

# 相依
- REQ-003-slash-commands（指令佇列語義）。
- REQ-011-config-layers（SSH/無剪貼簿偵測可走設定/環境）。

# 建議里程碑
M3 — 小型 UX 指令；可與 `/rename`、`/status` 同批。

# 開放問題
- 複製單一 code block 時是否含外層 ``` 圍欄？文件未明示；預設建議：僅複製區塊內容（使用者貼到編輯器直接可用），`w` 寫檔則同規則。
- `w` 寫檔的預設路徑與命名規則（cwd？暫存檔？）文件未定義。
