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
事實核對（2026-12-12）：
1. changelog v0.3.0-rc.1 第 8 行：`SA-206: 新增 ommd --list-models：列出目前端點的可用模型 ID（每行一個）後結束。` ✅（已改為使用者看得懂的功能說明）
2. SA-206 重號裁決（更正）：backlog 行 289 SA-206 `--list-models`（Done）與行 17 `SA-206-swe-ommd-task-mismatch-defect`（Pending, defect）並存；VS Code Insiders 已重號為 SA-222（Done，行 16），SA-211 已為 `--project` 選項（Pending，行 326）。故 `--list-models` 保留 SA-206，VS Code Insiders 已為 SA-222，**不需再重號為 SA-211**（SA-211 已佔用）。任務 ID 重複問題已透過 SA-222 拆分解決，backlog 凍結亦無須再動。✅
3. usage.md：第 124 行 `### --vscode-insiders 旗標（對應 SA-206）`（標題已正確）、第 130 行 `### --list-models`（已新增）；重複的 `### 背景會話管理指令（SA-062-swe-1131）` 標題已刪除（rg 找不到該文字）。✅
4. 公告重發時「使用方式教學」指向 usage.md `### --list-models` 區段（該區段存在且正確）。✅

**Done：** 2026-12-12
