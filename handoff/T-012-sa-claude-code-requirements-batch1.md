**Task ID:** T-012
**From:** lead (wD:pT)
**To:** sa
**Assignee:** sa (wD:p18)
**Background:** oh-my-moda 的目標是對標 Claude Code（見 oh-my-omda/docs/requirements/proposal-oh-my-moda.md 的 parity matrix 與 M0–M3）。sa（系統分析）為常駐角色，持續分析 Claude Code 功能並寫成需求，交給 pm 排入 proposal／backlog。本單為第 1 批。
**Scope:** 只新增檔案於 /home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/requirements/sa/，不得修改程式碼、proposal 或 AGENTS.md。不要載入任何 skill，不要用佔位文字。
1. 資料來源（擇可用者，需在文件中註明來源）：`claude --help` 與各子命令 help、本機 ~/.claude/ 設定結構、Claude Code 官方文件（https://code.claude.com/docs，若可上網）、proposal 的 parity matrix。不得憑空臆測；無法驗證的行為標示「待確認」。
2. 建立 `docs/requirements/sa/README.md`：Claude Code 功能清單總表（功能區、說明、oh-my-moda 現況：有/部分/無、建議里程碑、對應 REQ 檔）。至少涵蓋：內建工具（Read/Write/Edit/Bash/Glob/Grep/WebFetch 等）、權限模式、slash commands、hooks、MCP、subagents、skills、memory/CLAUDE.md、context compaction、session resume、設定檔層級、非互動模式（-p / 輸出格式）。
3. 本批挑 5 個優先功能區（優先順序依 proposal M1–M2 缺口），各寫一份 `docs/requirements/sa/REQ-0NN-<slug>.md`，欄位：功能描述、Claude Code 行為（含來源）、使用者故事、功能需求（FR 編號）、非功能需求、驗收條件（可測試）、相依、建議里程碑、開放問題。
**Acceptance Criteria:**
- README.md 總表 ≥ 12 個功能區；5 份 REQ 檔，每份 FR ≥ 3、驗收條件 ≥ 3 且可測試。
- 每份 REQ 都有「來源」欄位；`rg -c 'remains unchanged|TODO: fill' docs/requirements/sa/` 為 0。
- 完成後通知 pm：`herdr agent prompt wD:pW "T-012 需求第 1 批已完成：/home/ubuntu/Workspace/oh-my-moda/oh-my-omda/docs/requirements/sa/README.md，請 Read 後依 REQ 檔更新 proposal backlog，回覆 lead (wD:pT)。不要載入任何 skill。"`
**Artifact Location:** oh-my-omda/docs/requirements/sa/
**Reply:** 回報檔案清單（wc -l）、5 個 REQ 標題、下一批建議的功能區。
