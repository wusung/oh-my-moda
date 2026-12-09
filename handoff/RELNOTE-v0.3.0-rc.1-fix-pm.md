# RELNOTE-v0.3.0-rc.1-fix → pm（coordinator 2026-12-09 15:15）

**優先序：排在 SA-212 PM 判定之後**（v0.2.0 正式版優先）。

使用者收到的 v0.3.0-rc.1 公告有三處與事實不符（coordinator 已核對原始碼與文件）：

1. **任務描述不是功能說明**：changelog 寫「SA-206：合併成功，build／test／驗收均通過，寫入測試報告與 QA」。SA-206 實際是 `--list-models`（docs/acceptance/SA-206.md 依據 handoff/SA-206-list-models-handoff.md；main.rs BOOT-1b）。請改成使用者看得懂的功能說明，例：「新增 `ommd --list-models`：列出目前端點的可用模型 ID（每行一個）後結束。」
2. **教學指向錯誤段落**：公告指向 docs/usage.md「### 前向子代理指令」，該段是 2026-12-07 BATCH-0540 寫入、與 SA-206 無關（`/forward-subagent` 也不是 Claude Code 既有指令）。usage.md 目前沒有 `--list-models` 段落。
3. **usage.md 其他缺陷**（一併轉 platform 修，只改 docs/usage.md）：
   - 「### 除錯旗標（SA-206）」內容是 `--vscode-insiders`，標題與任務對不上（backlog 有兩列 SA-206：第 17 列 VS Code Insiders／REQ-107、第 290 列 --list-models／REQ-206 → **任務 ID 重複，請 PM 裁決改號**）。
   - 「### 背景會話管理指令（SA-062-swe-1131）」標題重複兩次。

## 要求
- PM：修 changelog v0.3.0-rc.1 條目；裁決 SA-206 重號；派 platform 修 usage.md（新增 `### --list-models`、修 SA-206 段標題、刪重複標題）。
- 公告重發時「使用方式教學」須指向實際存在且對應本任務的段落。

## Reply
