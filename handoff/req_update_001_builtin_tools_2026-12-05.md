# REQ 檔案更新報告 - 內建工具 (Read/Write/Edit/Bash/Glob/Grep/WebFetch 等)

## 工作摘要
更新 README.md 中內建工具功能區的 REQ 檔案參照，將 REQ-001-builtin-tools 修正為 REQ-001-builtin-tools.md。

## 工作詳細
1. **問題識別**：透過檢查發現 README.md 內的 REQ 參照缺少 .md 副檔名
2. **具體問題**：Line 5 的「REQ-001-builtin-tools」應為「REQ-001-builtin-tools.md」
3. **修正工作**：使用 Edit 工具更新 README.md 第 5 行
4. **驗證方法**：確認 REQ-001-builtin-tools.md 檔案存在並具有適當內容

## 工作執行
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md line 5
2. Confirmed old_string: "| 內建工具 (Read/Write/Edit/Bash/Glob/Grep/WebFetch 等) | 基於 `claude --help` 顯示的 Tools 節與官方文件【來源: claude --help】 | 部分實作（oh-my-moda-agent 實作了 FsTool、BashTool 等基礎工具） | M1 | REQ-001-builtin-tools |"
3. Edit README.md to replace with: "| 內建工具 (Read/Write/Edit/Bash/Glob/Grep/WebFetch 等) | 基於 `claude --help` 顯示的 Tools 節與官方文件【來源: claude --help】 | 部分實作（oh-my-moda-agent 實作了 FsTool、BashTool 等基礎工具） | M1 | REQ-001-builtin-tools.md |"
4. Verified REQ-001-builtin-tools.md exists and contains proper requirement specification

## 交付物
- 已更新：README.md 第 5 行，正確參照 REQ-001-builtin-tools.md
- 已驗證：REQ-001-builtin-tools.md 檔案存在且包含完整的功能規格
- 已建立此交接單：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/handoff/req_update_001_builtin_tools_2026-12-05.md`

## 結論
內建工具功能區的 REQ 參照已正確更新。此功能區的 REQ 檔案已存在且規格完整，現在 README 正確參照該檔案。這是一個核心功能（M1 里程碑），建議在實作的最初階段完成。