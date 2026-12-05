# REQ 檔案更新報告 - 狀態檢視

## 工作摘要
更新 README.md 中 狀態檢視 功能區的 REQ 檔案參照，將 REQ-097-status-command 修正為 REQ-097-status-command.md。

## 工作詳細
1. **問題識別**：透過檢查發現 README.md 內的 REQ 參照缺少 .md 副檔名
2. **具體問題**：Line 113 的「REQ-097-status-command」應為「REQ-097-status-command.md」
3. **修正工作**：使用 Edit 工具更新 README.md 第 113 行
4. **驗證方法**：確認 REQ-097-status-command.md 檔案存在並具有適當內容

## 工作執行
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md line 113
2. Confirmed old_string: "| 狀態檢視 (/status) | 官方文件 commands：Settings → Status 分頁；版本/模型/帳號/連線；`Session kind`（background job · attached/unattended、interactive）；回應進行中可立即執行 | 未實作 | M3 | REQ-097-status-command |"
3. Edit README.md to replace with: "| 狀態檢視 (/status) | 官方文件 commands：Settings → Status 分頁；版本/模型/帳號/連線；`Session kind`（background job · attached/unattended、interactive）；回應進行中可立即執行 | 未實作 | M3 | REQ-097-status-command.md |"
4. Verified REQ-097-status-command.md exists and contains proper requirement specification

## 交付物
- 已更新：README.md 第 113 行，正確參照 REQ-097-status-command.md
- 已驗證：REQ-097-status-command.md 檔案存在且包含完整的功能規格
- 已建立此交接單：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/handoff/req_update_097_status_command_2026-12-05.md`

## 結論
狀態檢視 功能區的 REQ 參照已正確更新。此功能區的 REQ 檔案已存在且規格完整，現在 README 正確參照該檔案。這是一個 M3 里程碑的功能。