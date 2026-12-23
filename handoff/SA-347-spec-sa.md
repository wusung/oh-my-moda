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
