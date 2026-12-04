# 功能說明
`/theme` 指令切換 Claude Code 的色彩主題：內建 auto（跟隨終端機明暗）、light/dark 變體、色盲友善（daltonized）主題、ANSI 主題（沿用終端機調色盤），以及使用者/外掛提供的自訂主題（`~/.claude/themes/` 或 plugin）。也可在指令內選擇「New custom theme…」建立自訂主題。

# Claude Code 行為（來源）
基於官方文件 https://code.claude.com/docs/en/commands（擷取「`/theme`」條目）：
- `/theme`：Change the color theme. Includes an `auto` option that matches your terminal's light or dark background, light and dark variants, colorblind-accessible (daltonized) themes, ANSI themes that use your terminal's color palette, and any custom themes from `~/.claude/themes/` or plugins. Select **New custom theme…** to create one.{: .doc}
- 主題選擇器開啟時，`Ctrl+T` 可切換程式碼區塊語法高亮（見 interactive-mode：Toggle syntax highlighting for code blocks，僅在 `/theme` 選單內有效）。{: .doc}
- `/config` 的 `theme=` key=value 形式可直接設定（如 `/config theme=dark`），且可用於非互動模式與 Remote Control。{: .doc}

# 使用者故事
作為長時間盯著終端機的開發者，我希望選擇適合自己環境（深淺色、色盲、僅 ANSI 16 色）的主題，並能自訂品牌色主題，而不是綁死單一配色。

# 功能需求 (FR)
- FR-083-01：系統必須實作 `/theme`：顯示主題選擇器，列出內建主題（auto/light/dark/light-daltonized/dark-daltonized/ANSI 變體，至少涵蓋文件列出的類別）與自訂主題。
- FR-083-02：`auto` 選項必須跟隨終端機背景明暗自動切換（以終端機背景查詢或 COLORFGBG/OSC 11 為準）。
- FR-083-03：colorblind-accessible（daltonized）主題必須成對提供 light/dark 版本，避免僅靠紅綠區分 diff 等狀態。
- FR-083-04：ANSI 主題必須僅使用終端機 16 色調色盤，不自訂 RGB。
- FR-083-05：自訂主題：從 `~/.claude/themes/`（使用者層）與 plugin 的 themes 目錄載入；選擇器提供「New custom theme…」引導建立；格式錯誤的主題檔跳過並提示，不得使啟動失敗。
- FR-083-06：主題選擇持久化至使用者設定（settings.json `theme` 欄位）；`/config theme=<name>` 必須等效且可在非互動模式使用。
- FR-083-07：color 切換僅影響 UI 渲染，不得影響 transcript 內容或複製出的文字。
- FR-083-08：`/theme` 選單開啟時，`Ctrl+T` 必須切換語法高亮（對應 `syntaxHighlighting` 設定且持久化）。

# 非功能需求 (NFR)
- NFR-083-01：切換主題不得重繪整個畫面造成閃爍（就地重繪或局部更新）。
- NFR-083-02：所有內建主題的對比度須滿足 WCAG AA（正文 ≥ 4.5:1）——以腳本驗證，不以人工目測為準。
- NFR-083-03：自訂主題檔解析失敗僅影響該檔（跳過＋警告），不得影響其他主題或啟動流程。

# 驗收條件（可測試）
- AC-083-01：`/theme` 列出至少 auto、light、dark、daltonized 成對、ANSI 成對；選擇 dark 後 UI 立即更新，重啟後仍為 dark。
- AC-083-02：`/config theme=auto` 於 `-p` 非互動模式成功套用；設定檔含 `"theme": "auto"`。
- AC-083-03：將背景切換（模擬 COLORFGBG 變化）後開新會話，auto 主題隨之切換 light/dark。
- AC-083-04：放入語法錯誤的 `~/.claude/themes/broken.json`，啟動與選單皆不崩潰，且輸出含警告標明該檔。
- AC-083-05：`/theme` 選單內 `Ctrl+T` 切換語法高亮，再次開啟 `/theme` 狀態保留。
- AC-083-06：所有內建主題文字對背景對比度 ≥ 4.5:1（腳本量測）。

# 相依
- REQ-011-config-layers（`theme` 設定持久化與 `/config` 寫入）。
- REQ-003-slash-commands（`/theme` 為內建指令）。
- REQ-022-betas（`/config` 的 Settings 介面共用實作）。
- REQ-063-plugin-command（plugin 提供主題的載入路徑）。

# 建議里程碑
M2 — UI 層功能，與 statusline、keybindings 同批交付。

# 開放問題
- 自訂主題檔的格式與欄位定義（JSON? JSONC? 支援哪些色票名？）文件未述明，需實作前確認。
- ommd 是否提供 `ommd theme` 子命令（非互動切換）？
- daltonized 主題的驗收是否納入 CI（自動對比度檢測）？
