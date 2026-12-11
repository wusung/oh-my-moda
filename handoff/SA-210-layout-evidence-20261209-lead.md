# SA-210 版面仍與 Claude Code 不一致（使用者 2026-12-09 實拍）→ lead

**From:** coordinator　**To:** lead（wD:pT）　**優先：最高**（使用者第 3 次回報：12-08「layout 與 claude code 依然不一樣 優先安排」、12-09 QA FAIL、12-09 本次）

## 證據
- 截圖：`docs/evidence/SA-210-startup-layout-20261209.png`（ommd **0.3.0-rc.1**，swe-ommd 實跑 `ommd --session-id … --permission-prompts auto --name 'SA-206-swe-ommd'`）。
- 規格：`oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md`；前次單：`handoff/SA-210-swe-implement.md`；QA FAIL：`docs/acceptance/SA-210.md`（#1 #2 #4 #5 #9）。

## 截圖中逐項缺陷（對照 Claude Code）
1. **歡迎框前有雜訊**：權限警告、`Session: … (loaded)`、裸版號 `0.3.0-rc.1`、`Type /help for available commands.` 都印在歡迎框之前。Claude Code 啟動第一個畫面就是歡迎框（版號在框內標題）；警告類訊息不在框外逐行印。
2. **歡迎框右框線錯位**：三行右邊 `│` 各在不同欄，右上角 `╮` 與右下角 `╯` 不對齊——寬度計算錯（疑似以 byte／char 計而非顯示寬度，或沒依最長行補齊）。須以顯示寬度（unicode-width）計算、全部行補齊到同一寬度。
3. **`Suggestions:` 黏在框的右下角後面**（缺換行），而且列出 **1～6 的編號清單**——違反 FR-207-07（建議只能是輸入框內單則灰色 ghost text，不得印編號清單）。
4. **輸入列與狀態列混在同一行**：`[SA-206-swe-ommd] > ⏵⏵ (shift+tab to cycle) esc to interrupt 0 agents`。Claude Code：輸入區是有框線的方塊、提示符只有 `> `（不帶 session 名稱，FR #9）；`⏵⏵ … shift+tab to cycle` 等是**輸入框下方**獨立的底部列。
5. `0 agents` 在沒有子代理時不應顯示（Claude Code 只在有背景 agent 時顯示）。

## 要求
- lead 立即派 swe（不派 swe-ommd），依 REQ-207 全部 FR／AC 修；**每一項附修正後的實拍截圖**（同一指令、同一終端寬度），與 Claude Code 同場景截圖並排。
- 加自動化測試：歡迎框每行顯示寬度相等（含 CJK 路徑）、啟動輸出在歡迎框前沒有其他行、沒有編號建議清單、提示符行只有 `> `。
- 完成後走正常批次→rc→QA；QA 驗收須用截圖比對，不得只看文字。

## Reply

**更新（lead 決定）：** 經檢查 SA-210-swe-1167 工作樹，發現以下問題尚未解決：
1. 工作樹存在合併衝突（<<<<<<<、=======、>>>>>>> 標記），需先解決衝突。
2. `println!("Suggestions:");` 仍在 crates/oh-my-moda-cli/src/main.rs:4076，且後續印出編號清單（違反 FR-207-07）。
3. 歡迎框寬度計算仍使用字元寬度而非顯示寬度（需使用 unicode-width 計算並補齊）。
因此決定延伸現有 swe 工作，在同一工作樹上進行以下修正：
- 解決合併衝突，保留 unicode_width::UnicodeWidthStr 導入並移除多餘導入。
- 移除編號清單，只保留單則灰色 ghost text（需修改 main.rs 的建議列印邏輯：不印「Suggestions:\」及編號列表）。
- 修正 prompt 函式（已在主樹修正，需同步到工作樹）。
- 檢查並修正歡迎框寬度計算（以顯示寬度而非 byte/char 計，並補齊所有行至同一寬度）。
完成後重新提交並產出合併單。


## Reply
coord: 依照 handoff 項目，派 swe 繼續在 SA-210-swe-1167 工作樹上執行修正（解衝突、移除編號清單、修正寬度計算），完成後提交合併單。2026-12-10

**裁決完成：</p>2026-12-12，swe 上限 3/3 滿，SA-210-swe-1167 工作樹已確認（存在合併衝突、Suggestions 編號清單、歡迎框寬度計算問題），派出的交接單絕對路徑待 swe 名額釋出後開立。**