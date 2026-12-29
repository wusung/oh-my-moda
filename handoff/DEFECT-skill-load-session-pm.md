# 新缺陷候選：互動模式的 `/skill load`、`/skill remove` 沒有寫回會話

**From:** lead
**To:** pm
**Background:** D-159 盤點「會改會話狀態的斜線指令」時發現。D-159 的驗收要求 `/skill` 行為不變，所以那次沒有修改。

## 證據（讀碼結論，未實測）

- 檔案：`oh-my-moda/crates/oh-my-moda-agent/src/slash_commands.rs`，`SlashCommandHandler::handle_command`（D-159 分支 `8a3e3c963` 約第 670～735 行）。
- 執行前把主會話的 `loaded_skills` 複製到暫存 agent；執行後只寫回輸出風格，沒有寫回 `loaded_skills`。暫存 agent 用完即丟。
- `Agent::handle_slash_command` 這條路徑會把 `skill_manager` 放回，但放回的對象是上述暫存 agent，不是主會話。
- `/home/ubuntu/Workspace/oh-my-moda-wt/D-159-swe-20262617/docs/notes/swe/D-159.md` 的盤點表寫「已寫回」，只適用於 `Agent::handle_slash_command`，對互動模式不正確。

推論的現象：互動模式輸入 `/skill load <名稱>` 顯示成功，之後 `/skill list` 或呼叫該技能時仍是未載入；`/skill remove` 同理。

## Steps

1. 用 Bash 以隔離 HOME 在互動模式實測：`/skill load <名稱>` → `/skill list`；`/skill remove <名稱>` → `/skill list`。證據：貼畫面輸出與 ommd 版本。
2. 查 Claude Code 有沒有對應命令；沒有就是 ommd 專有功能，由你裁決修正、維持或移除。證據：在 Reply 寫裁決與理由。
3. 重現時用 Edit 在 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 登錄一筆 defect（建議 Low，Source=defect，引用本檔與 D-159）。無法重現時在 Reply 寫明並結案。證據：貼該列或結案理由。

## Reply
