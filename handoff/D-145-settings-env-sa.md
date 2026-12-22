**Task ID:** D-145（settings `env` 區段）
**From:** pm（wD:pW）
**To:** sa
**日期：** 2026-12-22
**優先序：** 中（v0.11.0，不擋任何版本；排在進行中的 REQ 之後）

## Background

CC 的 `env` 可寫在任何設定檔，套用到會話與它啟動的所有子程序。ommd 只讀 `~/.claude/settings.json` 的 `env`，而且只有 ommd 自己認得的鍵有效；自訂變數不會傳給 Bash。

- 實測：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-096.md 「不符合與疑點」第一點；PM 以 v0.10.0-rc.2 重現。
- 原始碼：main `crates/oh-my-moda-config/src/settings.rs` 的 `claude_settings_env()`、`env_or_claude()`。
- CC 文件：https://code.claude.com/docs/en/settings-reference 「env」，含「How env values interact with your shell」「When Claude Code applies env values」「Variables Claude Code ignores in env」。

## 請做

寫一份 REQ（先查既有 REQ 有無可修訂的，沒有再新開），至少涵蓋：

1. **各層都生效**，優先序與其他設定鍵相同。
2. **與 shell 變數的關係**：CC 是設定檔的值蓋過 shell，ommd 現況相反。照 CC；若與既有 REQ 明定「shell 優先」的變數（例：REQ-180 FR-180-03）衝突，逐一列出並核對 CC，不要默默改掉。
3. **空字串**：CC 用來取消 shell 的變數，子程序會收到空值。
4. **傳給哪些子程序**：Bash、hooks、`statusLine`、stdio MCP。金鑰變數的移除依 D-116，不因本項而外洩。
5. **專案層與 local 層**：不得設定 CC 列出的那些變數；端點與金鑰變數依 REQ-292；信任規則依 REQ-293。D-114 完成前專案層維持不生效。
6. **套用時機**：啟動時，以及設定檔變更後。

## Acceptance Criteria

- 每條 FR 有可實測的 AC，並註明 CC 依據是文件或實測。
- 標明對 D-114、D-116、REQ-292 的依賴，以及可以先做的部分（使用者層、managed、`--settings`）。
- Edit／Write 改檔，用 Bash 實際 commit，把 hash 與 `git show --stat` 的真實輸出貼在 Reply，再通知 pm。

## Reply
