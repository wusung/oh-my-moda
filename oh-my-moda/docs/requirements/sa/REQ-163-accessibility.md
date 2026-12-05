# 功能描述

為 ommd 建立完整的**無障礙（accessibility）支援**：螢幕閱讀器模式（screen reader mode）將互動式 TUI 改為線性純文字輸出（無框線、無顏色語義、無重繪），讓 VoiceOver／NVDA 等螢幕閱讀器可直接朗讀；並提供螢幕放大鏡游標、減少動態效果、色盲友善主題、終端鈴聲等配套設定。取代並擴充現有 REQ-020-ax_screen_reader.md 與 REQ-023-ax-screen-reader.md 的薄規格（二者僅涵蓋 `--ax-screen-reader` 旗標；本 REQ 為其合併擴充版；2026-12-05 PM 裁決 SA-163 確認取代，二檔檔頭已標註 Superseded 並自 README 總表移除）。對標 Claude Code accessibility 文件（2026-12-05 讀取）。

背景：ommd 現況 `grep -ri -E 'screen.?reader|ax_screen|ACCESSIBILITY' crates/` 無命中（2026-12-05 實測），無任何無障礙實作。REQ-154（互動渲染）為前置依賴；`-p` 非互動模式本即純文字，不在本 REQ 範圍。

# 來源（官方文件逐字引用，2026-12-05 讀取）

來源：https://code.claude.com/docs/en/accessibility

> "Claude Code has a screen reader mode that replaces its visual terminal interface with plain, linear text. Instead of boxes, progress animations, and in-place redraws, Claude Code prints labeled lines that a screen reader such as VoiceOver or NVDA reads in order. You can hold a full conversation, approve tool permissions, and review output end to end."

> "Screen reader mode is opt-in. If you use a screen magnifier, reduced motion, or a colorblind-friendly theme instead of a screen reader, set `CLAUDE_CODE_ACCESSIBILITY`, `prefersReducedMotion`, or `theme` from the Accessibility settings table."

啟用方式與優先序（原文）：

> "If you combine methods, Claude Code applies the `--ax-screen-reader` flag over the `CLAUDE_AX_SCREEN_READER` environment variable, and the variable over the `axScreenReader` setting."

project settings 不得啟用（原文）：

> "Claude Code ignores both the `axScreenReader` key and a `CLAUDE_AX_SCREEN_READER` value under `env` in the project's `.claude/settings.json` and `.claude/settings.local.json`, whatever their value."
> "The startup line `Screen reader mode is off: project settings can't turn it on` means the project asked for screen reader mode and nothing else turns it on."

關閉與覆寫（原文）：

> "If you set `CLAUDE_AX_SCREEN_READER=0`, Claude Code keeps the mode off even when the setting is `true`."

啟動確認行與等待（原文）：

> "The first line Claude Code prints confirms the mode: `[Screen Reader Mode: on via flag]`, `[Screen Reader Mode: on via env]`, or `[Screen Reader Mode: on via settings]`."
> "After Claude Code prints the confirmation line at startup, it waits 3 seconds before it draws the prompt, so your screen reader can finish the line. Press any key to end the wait. To change the length of the wait, set `CLAUDE_AX_STARTUP_QUIET_MS`."

線性輸出規則（原文）：

> "No box-drawing characters for the interface chrome / No color-only cues / No redraws of content that hasn't changed. Progress spinners render as static text / Tables in Claude's replies read as `Header: value` sentences instead of a box-character grid / Diffs read as plain text, line by line with `+` and `-` marking added and removed lines, so you can hear the proposed change in a file edit approval prompt before you answer it"

> "Claude Code leaves everything it prints in your terminal's scrollback, so you can re-read earlier turns with your screen reader's review commands or your terminal's search."

標籤（原文表格）：`you:`（你的訊息）、`claude:`（回覆）、`thinking:`（思考）、`tool:`（工具活動）、`tool error:`（工具失敗）、`error:`（對話錯誤）、`warning:`（警告，例：切換 fallback model）、`Permission Required:`（待回答的權限提示）、`Cost:`（退出時的 session 成本摘要）。標籤亦可搜尋，供以 scrollback 跳轉。

互動（原文）：

> "In screen reader mode, menus you'd normally navigate with the arrow keys, including permission prompts, become numbered lists. Claude Code announces each option as a numbered line, then a `Select with numbers` prompt that names the valid range. Type the number of the option you want and press Enter."
> "Yes-or-no prompts ask for a typed answer instead of a two-option menu. Answer `y` or `n` and press Enter. `yes` and `no` also work."
> "The `/effort` selector, which is a slider outside screen reader mode, becomes the same kind of numbered list."
> "When you cycle permission modes with `Shift+Tab`, Claude Code announces the permission mode you land on, such as `[plan mode on]` or `[accept edits on]`. Claude Code prints the announcement once and doesn't repeat it on later redraws."

鈴聲（原文）：

> "In screen reader mode, Claude Code rings the terminal bell when: Claude finishes a reply / A prompt or dialog needs your answer, such as a permission prompt / A tool that ran longer than 5 seconds finishes."

其他設定（原文表格）：`CLAUDE_AX_STARTUP_QUIET_MS`（v2.1.217+，確認行後繪製 prompt 前的等待毫秒數）、`CLAUDE_AX_PREPARK_MS`（v2.1.233+，寫入新/變更行前游標停駐於行首的毫秒數）、`CLAUDE_CODE_ACCESSIBILITY=1`（螢幕放大鏡用的可見終端游標，v2.1.218+ 亦跟隨 `/config`、`/plugin` 等選單高亮列）、`prefersReducedMotion`（spinner/shimmer 等動畫減少或關閉）、`theme`（`dark-daltonized`／`light-daltonized` 色盲友善主題）、`preferredNotifChannel=terminal_bell`（非 SR 模式下 Claude 等待你時按鈴）。

OSC 133（原文）：

> "Claude Code emits OSC 133 shell-integration markers at turn boundaries, so your terminal's jump-to-previous-prompt key moves between turns without reading through the whole transcript: iTerm2: Cmd+Shift+Up; VS Code terminal: Ctrl+Up on Windows, Cmd+Up on macOS; Windows Terminal: no key by default; bind the `scrollToMark` action; Kitty and Ghostty: check the terminal's documentation. macOS Terminal doesn't act on the markers, and Claude Code doesn't emit them in WezTerm."

刪除文字公告（原文）：刪除字詞（`Ctrl+W`／`Alt+D`／macOS `Option+Delete`／Windows `Ctrl+Backspace`）、刪至行首（`Ctrl+U`／macOS `Cmd+Backspace`）、刪至行尾（`Ctrl+K`）時，Claude Code 會朗讀被刪除的文字。

# 現況（ommd，2026-12-05 實測）

- `grep -ri -E 'screen.?reader|ax_screen|ACCESSIBILITY|prefersReducedMotion|daltonized' crates/ --include='*.rs'`：無命中。無任何無障礙實作。
- README 總表有 REQ-020-ax_screen_reader（M1、未實作，薄規格）與 REQ-023-ax-screen-reader（M1、未實作，薄規格）兩列，內容僅涵蓋 `--ax-screen-reader` 旗標之「純文字輸出」一語，無啟用優先序、project settings 禁用、線性標籤、互動降級、鈴聲、OSC 133、配套設定等。
- 互動 TUI 渲染層現況依賴 REQ-154（互動模式渲染，M2，Pending）；本 REQ 的渲染語意建立於其上。

# 使用者故事

作為依賴螢幕閱讀器（VoiceOver/NVDA）或螢幕放大鏡的開發者，我希望 ommd 互動模式能以純線性文字呈現所有互動元素（選單、權限提示、進度、差異預覽），讓我的輔助技術能正確朗讀、且我能看見游標位置；並能在個人設定中持久開啟，而不被專案 repo 的設定偷偷開啟或關閉。

# 功能需求 (FR)

## A. 啟用與優先序
- FR-163-01：支援三種啟用法：`--ax-screen-reader`（單次）、`CLAUDE_AX_SCREEN_READER=1`（shell）、user settings `"axScreenReader": true`（全機器）。優先序：flag > env var > user setting；`CLAUDE_AX_SCREEN_READER=0` 使模式關閉，即使 user setting 為 true。
- FR-163-02：project settings（`.claude/settings.json`、`.claude/settings.local.json`）中的 `axScreenReader` 與 `env.CLAUDE_AX_SCREEN_READER` 一律被忽略（無論其值為何）；未經其他方式啟用且 project 要求開啟時，啟動印出 `Screen reader mode is off: project settings can't turn it on`。
- FR-163-03：確認行三態：`[Screen Reader Mode: on via flag|env|settings]`；啟用時於第一行印出；之後等待 3 秒（或 `CLAUDE_AX_STARTUP_QUIET_MS` 毫秒；任意鍵可提前結束等待）才繪製第一個 prompt。
- FR-163-04：模式狀態可經 `/status`（或等價診斷輸出）查得；不因模式改變任何對話語意、權限矩陣或工具行為（僅呈現層）。

## B. 線性文字渲染（啟用時）
- FR-163-05：介面不得輸出框線（box-drawing）、不得以顏色作為唯一語意訊號、不得就地重繪未變更內容；進度 spinner 改為靜態文字。
- FR-163-06：表格以 `Header: value` 逐行句格式輸出；diff 以純文字逐行輸出，行首 `+`／`-` 標記新增與刪除。
- FR-163-07：每則訊息以標籤起行：`you:`、`claude:`、`thinking:`、`tool:`、`tool error:`、`error:`、`warning:`、`Permission Required:`、`Cost:`；標籤須可於 scrollback 中被搜尋定位。
- FR-163-08：終端游標保持於輸入行（caret 位置）；輸入行尾輸入或 Backspace 時僅寫入變更字元；Word/行刪除（`Ctrl+W`／`Alt+D`／`Option+Delete`／`Ctrl+Backspace`／`Ctrl+U`／`Cmd+Backspace`／`Ctrl+K`）時公告被刪除文字。
- FR-163-09：Shift+Tab 切換 permission mode 時公告所到模式（如 `[plan mode on]`、`[accept edits on]`），僅公告一次，不於後續 redraw 重複。
- FR-163-10：卷軸保留：所有印出內容留在 scrollback；`tui` 設定在本模式被忽略，一律線性捲動輸出。

## C. 互動降級
- FR-163-11：方向鍵選單（含 permission prompt）改為編號清單：每選項一行編號，末行 `Select with numbers` 並標明有效範圍；輸入編號＋Enter 選取；輸入越界編號時朗讀有效範圍並可重試；`Escape` 取消（提示以 `or Escape to cancel` 結尾時）。
- FR-163-12：`/effort` 滑桿降級為同格式編號清單。
- FR-163-13：是非題（yes/no）以打字作答：`y`／`n`／`yes`／`no`＋Enter。

## D. 注意力訊號
- FR-163-14：模式啟用時以下事件觸發終端鈴（terminal bell）：Claude 完成回覆、有待回答的 prompt/dialog（如權限提示）、執行超過 5 秒的工具完成。
- FR-163-15：（僅 SR 模式下發出；正常模式不發出——PM 裁決 SA-163 OQ-3）turn 邊界發出 OSC 133 標記，使支援終端的 jump-to-previous-prompt 可用；macOS Terminal 與 WezTerm 不發或無法作用時不報錯。

## E. 配套設定（獨立於模式，可單獨使用）
- FR-163-16：`CLAUDE_CODE_ACCESSIBILITY=1`：終端游標保持可見於螢幕放大鏡之下並跟隨輸入 caret；v2.1.218 起亦跟隨 `/config`、`/plugin` 等選單高亮列。
- FR-163-17：`prefersReducedMotion=true`：spinner／shimmer 等動畫減少或停用。
- FR-163-18：`theme`：支援 `dark-daltonized`、`light-daltonized` 色盲友善主題（`/theme` 亦可切換）。
- FR-163-19：`preferredNotifChannel="terminal_bell"`：非 SR 模式下，Claude 等待使用者時以終端鈴通知。
- FR-163-20：`CLAUDE_AX_PREPARK_MS`（v2.1.233+）：寫入新／變更行前游標停駐行首之毫秒數；`CLAUDE_AX_STARTUP_QUIET_MS`（v2.1.217+）：確認行後繪製 prompt 前之等待毫秒數。皆為可選；未設則用預設（3 秒）。
- FR-163-21：`CLAUDE_AX_SCREEN_READER=0` 明確停用之語意優先於 user setting `axScreenReader=true`（同 FR-163-01）。

## F. 已知限制（文件化，非缺陷）
- FR-163-22：不因偵測到螢幕閱讀器而自動開啟；`/plan` 等「以指令切換 mode」不公告；attach 背景 session（alternate screen、無原生 scrollback）行為與一般 fullscreen 相同；成本僅於退出時公告（`Cost:`）；`-p` 非互動模式不受本模式影響（本即純文字）。文件須載明上述限制與「we do not auto-detect」立場。
- FR-163-23：OSC 133 標記之終端支援度：iTerm2（Cmd+Shift+Up）、VS Code terminal（Ctrl+Up／Cmd+Up）、Windows Terminal（需綁定 `scrollToMark`）、Kitty／Ghostty（依各自文件）；macOS Terminal 不作用；WezTerm 不發送。文件須列明。

# 非功能需求 (NFR)

- NFR-163-01：啟用 SR 模式不得改變任何模型請求內容、工具權限判定、hook 執行、或退出碼語意（純呈現層變更）。
- NFR-163-02：SR 模式下無重繪造成的閃爍；行輸出一次成行（atomic line writes），避免螢幕閱讀器讀到半行。
- NFR-163-03：啟動等待（FR-163-03）可按鍵取消；未啟用模式時無任何額外延遲。
- NFR-163-04：與 fullscreen/alternate screen 互斥：SR 模式下忽略 `tui` 設定，一律 scrollback 輸出。
- NFR-163-05：色盲主題不得僅以色相區分狀態（須併用符號/文字）。

# 驗收條件（可測試）

- AC-163-01：`ommd --ax-screen-reader -p "只回覆 OK"`：輸出無 ANSI 樣式序列、無框線字元；exit 0。
- AC-163-02：三種啟用法分別生效（flag／`CLAUDE_AX_SCREEN_READER=1`／user settings `axScreenReader:true`），且優先序成立：flag 覆蓋 env、env 覆蓋 setting；`=0` 之 env 覆蓋 setting=true。
- AC-163-03：project `.claude/settings.json` 設 `axScreenReader:true` 與 `env.CLAUDE_AX_SCREEN_READER=1`：啟動不進入 SR 模式，且印出 `Screen reader mode is off: project settings can't turn it on`。
- AC-163-04：SR 模式啟動印出 `[Screen Reader Mode: on via flag|env|settings]`；3 秒（或 `CLAUDE_AX_STARTUP_QUIET_MS=100` 設為 100ms）後才繪製 prompt；按任意鍵提前結束等待。
- AC-163-05：對話輸出含標籤行（`you:`、`claude:`、`tool:`…），表格以 `Header: value` 輸出、diff 以 `+`/`-` 純文字輸出；全程無框線字元（U+2500–U+257F）。
- AC-163-06：SR 模式下無顏色語意：所有狀態以文字表達（以 `NO_COLOR` 環境與 `TERM=dumb` 下重跑驗證亦成立）。
- AC-163-07：permission prompt 以編號清單呈現，`Select with numbers` 末行標示有效範圍；輸入越界編號 → 朗讀有效範圍並可重試；`Escape` 取消。
- AC-163-08：`/effort` 呈現為編號清單；yes/no 提示接受 `y`/`n`/`yes`/`no`。
- AC-163-09：Shift+Tab 切換模式時印出 `[plan mode on]` 類單行公告，且不重複印出。
- AC-163-10：Claude 完成回覆／待回答 prompt／>5s 工具完成 → 終端鈴響（以 pty 測試擷取 BEL 字元）。
- AC-163-11：`CLAUDE_CODE_ACCESSIBILITY=1` 時游標保持可見（實作層級驗證：cursor visibility escape 存在；`/plugin` 開啟時高亮列移動時游標跟隨——v2.1.218+ 語意）。
- AC-163-12：`prefersReducedMotion=true` 時無 spinner 動畫輸出；`theme=dark-daltonized` 可套用且不崩潰。
- AC-163-13：（僅 SR 模式下發出）turn 邊界輸出 OSC 133 標記（以 `cat -v` 檢視擷取）；正常模式不輸出；macOS Terminal／WezTerm 文件註明例外。
- AC-163-14：`/status` 顯示 SR 模式 on/off 及啟用來源（flag/env/settings/off）。
- AC-163-15：`-p` 非互動模式輸出與本功能無關（與啟用前逐位元組一致，除明示變更外）。

# 裁決紀錄（2026-12-05，PM 裁決 SA-163；handoff/SA-163-pm-ruling.md）

- OQ-1（里程碑）：**M2，與 REQ-154 同期，不併入 REQ-154**；排程不得早於 REQ-154 設計定案；無 Gate 1；Priority=Medium（SA-163，commit 6d3d507）。
- OQ-2（既有 REQ 處置）：本 REQ **取代** REQ-020-ax_screen_reader.md 與 REQ-023-ax-screen-reader.md。二檔**檔案保留**、檔頭已標註「Superseded by REQ-163（2026-12-05，PM 裁決 SA-163）」；README 總表三列合併為 REQ-163 一列（本次修訂一併完成）；backlog SA-020／SA-023（Done）不動；SA-080 已由 PM 改標 `Superseded`（併入 SA-163 追蹤，不再單獨排程）。
- OQ-3（OSC 133 觸發範圍）：**僅 SR 模式下發出；正常模式不發出**（FR-163-15、AC-163-13 已註記）。未來若需恆發，另案裁決。
- OQ-4（CLAUDE_AX_*）：`CLAUDE_AX_STARTUP_QUIET_MS`（確認行後繪製 prompt 前等待毫秒數，預設 3000）與 `CLAUDE_AX_PREPARK_MS`（寫入新／變更行前游標停駐行首毫秒數）**照抄納入本期**＝FR-163-20；AC-163-04 以 `CLAUDE_AX_STARTUP_QUIET_MS=100` 驗證。
- OQ-5（自動偵測）：**不做螢幕閱讀器自動偵測**（照 CC）；ommd 不得以環境啟發式（程序名、TERM_PROGRAM 等）自動開啟 SR 模式；文件須載明「we do not auto-detect」（FR-163-22 已載明）。
- OQ-6（backlog 狀態）：**PM 已更新**——SA-080 → `Superseded`（併入 SA-163）；SA-020／SA-023 維持 Done；SA-163 備註已同步。SA 未自行改動 backlog。

# 依賴

- REQ-154（互動模式渲染，M2，Pending）— SR 模式的線性輸出建立於其渲染層之上；排程不得早於其設計定案（PM 裁決 SA-163 OQ-1）。
- REQ-020-ax_screen_reader.md／REQ-023-ax-screen-reader.md — 已由本 REQ 取代（PM 裁決 SA-163 OQ-2；二檔檔頭標註 Superseded，總表合併為本列）。
- REQ-097（/status）— 模式狀態查詢沿用其呈現面。
- REQ-011（settings 系統）— user settings `axScreenReader`／`prefersReducedMotion`／`theme`／`preferredNotifChannel` 之載體；project-settings 忽略語意需 settings 層支援 provenance 標記（同 REQ-118/161 模式）。
- 與 REQ-162（OTel）正交；SR 模式下 telemetry 行為不變。

# 里程碑

**M2（PM 裁決 SA-163 確認）**。與 REQ-154 同期；排程不得早於 REQ-154 設計定案；無 Gate 1（純本地呈現層，不經 moda 端點）。實作載體（TUI 抽象 vs 專用線性渲染器）屬 Lead 技術裁決。派工前置：(1) 本修訂合入 main；(2) Lead 確認 REQ-154 設計定案時程並排程 SA-163（同 M2）。
