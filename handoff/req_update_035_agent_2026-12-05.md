# REQ 檔案更新報告 - 代理指定 (--agent)

## 工作摘要
更新 README.md 中 代理指定 (--agent) 功能區的 REQ 檔案參照，將 REQ-035-agent 修正為 REQ-035-agent.md。

## 工作詳細
1. **問題識別**：透過檢查發現 README.md 內的 REQ 參照缺少 .md 副檔名
2. **具體問題**：Line 20 的「REQ-035-agent」應為「REQ-035-agent.md」
3. **修正工作**：使用 Edit 工具更新 README.md 第 20 行
4. **驗證方法**：確認 REQ-035-agent.md 檔案存在並具有適當內容

## 工作執行
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md line 20
2. Confirmed old_string: "| 代理指定 (--agent) | `claude --help` 顯示 `--agent <agent>` 選項，說明「Agent for the current session. Overrides the 'agent' setting.」【來源: claude --help】 | 未實作（oh-my-moda 目前未實作代理指定選項） | M1 | REQ-035-agent |"
3. Edit README.md to replace with: "| 代理指定 (--agent) | `claude --help` 顯示 `--agent <agent>` 選項，說明「Agent for the current session. Overrides the 'agent' setting.」【來源: claude --help】 | 未實作（oh-my-moda 目前未實作代理指定選項） | M1 | REQ-035-agent.md |"
4. Verified REQ-035-agent.md exists and contains proper requirement specification

## 交付物
- 已更新：README.md 第 20 行，正確參照 REQ-035-agent.md
- 已驗證：REQ-035-agent.md 檔案存在且包含完整的功能規格
- 已建立此交接單：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/handoff/req_update_035_agent_2026-12-05.md`

## 結論
代理指定 (--agent) 功能區的 REQ 參照已正確更新。此功能區的 REQ 檔案已存在且規格完整，現在 README 正確參照該檔案。這是一個 M1 里程碑的功能。