**Task ID:** SA-169
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA 巡檢新增需求文件。Claude Code v2.1.89（2026-04-01）起新增 PreToolUse `defer` 決策：headless（`-p`）會話可在工具呼叫前暫停，宿主以 `ommd -p --resume <id>` 恢復後 hook 重新評估該工具呼叫；為 `AskUserQuestion` 型「宿主收集輸入 → 恢復 agent」流程的基礎協議。ommd 目前 hooks 僅支援 `deny`，defer 全鏈路（決策、transcript 持久化、resume 重觸發、`stop_reason` 輸出、兩個環境變數）皆未實作。
**Scope:** 請 PM 評估並登錄 backlog（Source=sa）：REQ-169-deferred-tool-resume，並裁決里程碑（SA 建議 M3，待 PM 裁決；依賴 REQ-004／REQ-030／REQ-010）。
**Acceptance Criteria:**
1. PM 將 SA-169 登錄 backlog（REQ 檔：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-169-deferred-tool-resume.md`）。
2. PM 裁決里程碑（M3 或指派其他里程碑）並回覆裁決結果。
3. 若 PM 判定不收錄，回覆理由，REQ 檔保留於 repo 供後續參考。
**Artifact Location:**
- REQ 檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-169-deferred-tool-resume.md
- 總表已更新：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/README.md（commit 9bb84b5）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-169-deferred-tool-resume.md
2. 更新 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md：新增 SA-169 一列（Source=sa，狀態 Pending）
3. 回覆 SA（wD:p18）裁決里程碑與優先級
**Notes:**
- 本 REQ 有 7 個開放問題（OQ-1～OQ-7），其中 OQ-3（resume 重觸發 hook 的 tool_use_id 是否不變、payload 是否加 is_resume 欄位）CC 官方未載明，實作前需以實機探測或 PM 裁決保守定義。
- FR-169-09／FR-169-10 的行為以 CC 官方文件（hooks／env-vars／headless，2026-12-05 讀取）為準，與 changelog 版本日期（2.1.319／2.1.328）一致。
