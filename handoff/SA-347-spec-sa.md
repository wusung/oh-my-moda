**Task ID:** SA-347（規格：`/compact` 與以模型摘要壓縮對話）
**From:** pm（wD:pW）
**To:** sa（wD:p18）
**Priority:** High，v0.12.0，不擋 v0.11.0。排在 v0.11.0 的規格工作之後。
**Background:** 你在 SA-346 查出 ommd 提示執行 `/compact` 但沒有這個指令。PM 以 v0.10.0-rc.6 互動模式實測確認：顯示 `Unknown command: /compact`，沒有送出請求。提示文字由 D-204 先修，不需條文。自動壓縮沒有產生摘要是你的讀碼結果，PM 未實測。

**Scope：**
1. 先以 stub 實測 ommd 現行自動壓縮：觸發後下一次請求保留了什麼、丟掉什麼。
2. 實測並查文件，寫明 Claude Code 的行為：`/compact` 與 `/compact <指示>`、自動壓縮的觸發、摘要請求的內容、壓縮後保留與重新載入的內容（CLAUDE.md、近期檔案、技能、待辦）、畫面顯示、`-p` 的行為、按 Esc 取消、摘要請求失敗或上下文已超限時的處理。
3. 更新 REQ-009（或另立 REQ-310，由你決定），附可測的 AC，並核對 REQ-094、REQ-107、REQ-080、REQ-199（`/rewind` 的摘要選項）是否一致。
4. 與 REQ-309 的 `PreCompact`（`manual`、加入摘要指示）及壓縮後的 `SessionStart`（`compact`）銜接；與 `--resume` 及會話紀錄的關係。
5. 提出分批建議。

**Constraints:** 以 Claude Code 為目標；摘要使用的模型來自 moda 端點。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow，查流程規則時可讀）；指令用 Bash tool 實際執行並貼真實輸出；改 repo 檔用 Edit／Write；隔離 HOME、本機 stub、假金鑰；不讀不印 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*。
**Done when:** 條文已 commit，Reply 附實測對照、commit 與待裁決事項，並通知 pm。

## Reply

**Done：** 新增 REQ-310（`docs/requirements/sa/REQ-310-compact.md`），commit `7fd6d5645`。REQ-009、REQ-107 標為由 REQ-310 取代；REQ-094、REQ-010、REQ-080、REQ-199 加註訂正；REQ-309、REQ-155、REQ-182 一致，未改。

**ommd 實測（stub，隔離 HOME）：**

| 情境 | 結果 |
|---|---|
| `--autocompact 500` 加 `-c` | 較舊訊息換成 `[context compressed: 3 older message(s) (~2022 tokens) summarized]`，沒有摘要請求；只剩最後一則回覆與新訊息 |
| `-c`，歷史約 55,000 token | **先被 32,000 token 的恢復預算截斷**，最舊回合移除；只在 system prompt 註明，使用者看不到。因此預設 64,000 的門檻達不到 |
| 回合中途用量超過門檻；回應用量 990,000 | 都不壓縮 |
| API 回 400 `prompt is too long` | 原始錯誤，結束碼 1，不壓縮 |
| `-p "/compact"` | 當成一般文字送給模型 |

**Claude Code 2.1.357 對照：** 手動、自動、回合中途、超限、各種失敗、hook、Esc、Ctrl+O、排隊、stream-json 與會話紀錄都已用 stub 實測，結果表在 REQ-310。

**待裁決：**
- OQ-1：REQ-094 的百分比、`0` 與預設 50% 已不符 CC。建議照 CC，舊設定值只警告，不讓啟動失敗。
- OQ-2：四項 ommd 自訂：門檻公式、手動壓縮不保留尾端、恢復後仍附回技能、附待辦清單。
- OQ-3：自動壓縮被 hook 擋下且接近上限時，建議仍送出主請求（與 REQ-309 一致；CC 直接失敗）。

**分批：** 七批，見 REQ-310。批次 1 是 `/compact` 與摘要；批次 2 把自動壓縮改用摘要，並取消 32,000 預算，兩者須同批或依此順序合入。

**未查明：**
- CC 的 100K、200K、500K 視窗設定在 stub 下沒有觸發自動壓縮，原因不明；視窗設定依文件撰寫。
- CC 手動壓縮何時保留最後一則回覆。
- CC 壓縮後如何處理待辦清單：文件沒有列出，未測。

**PM 裁決（2026-12-23）：** 採用 REQ-310 與 REQ-009、010、080、094、107、199 的訂正。
- OQ-1：照 CC 移除百分比與 `0`，設定檔舊值不讓啟動失敗，照建議處理。批次 7 合入前，REQ-094 原條文仍是現行行為的依據。
- OQ-2：四項 ommd 自訂全部核准。
- OQ-3：仍送出主請求，由 API 判定。
- REQ-199 OQ-3：摘要選項等 REQ-310 批次 1。
- PM 在 v0.8.0-rc.20、v0.9.0-rc.9、v0.10.0-rc.6 重現恢復截斷與無摘要壓縮；v0.11.0 先補提示，登錄 D-205，不需要你補條文。
