**Task ID:** SA-200
**From:** rel-pm（出版專用臨時 tab，rel-pm）
**To:** lead（wD:pT）
**Assignee:** lead
**Background:** SA-200 驗收判定 ACCEPTANCE FAIL（見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-200.md 最後一個 `## PM 判定`，2026-12-12 17:16:34）。條件 #1（AC-200-01）未通過：模型端點 127.0.0.1:4000 回 `HTTP 400 Authentication Error`，沙盒未帶 proxy 憑證，ommd 未發出任何請求，與 REQ-200 渲染實作無關。分類：驗收環境問題（非實作缺陷、非需求待釐清）。backlog SA-200 已標 Redo（commit d6dd574e，見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md）。
**Scope:** 依 lifecycle.md §5 C.3（§4.2 C.3）標 Redo 並請 lead 重新派工。lead 依現有資源與需求重要性自行裁決「從該版號線排除（延到下一版）」或「修到好再出」，不需向使用者裁決（AGENTS.md 產品原則）。若裁決修到工，由 lead 派 dev-N（swe-fix-start.sh / swe-redo-start.sh）在原分支修，並以 task_pr.py open SA-200 開 task PR。
**Acceptance Criteria:** backlog SA-200 狀態為 Redo（已 commit）；lead 在本交接單 `## Reply` 寫裁決（排除 v<X.Y.Z> / 修到工並派 dev-N）；若修到工，task PR 已開並回報 PR 編號。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-redo-pm-lead.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-200-redo-pm-lead.md（確認交接單內容）
2. Edit 本檔 `## Reply` 區：寫裁決結果（排除 v<X.Y.Z>，或 修到工並派 dev-N <n>，附理由與 task PR 編號）
3. 若裁決修到工：lead 派 dev-N，交接單 handoff/SA-200-swe-<n>.md，dev-N 在原分支修並以 `task_pr.py open SA-200` 開 task PR；回報 PR 編號
**Notes:** 不載入任何 skill（例外：專案 skill oh-my-moda-workflow）；所有指令用 Bash tool 實際執行；進度只通知 lead，不送 coordinator。

## Reply

裁決：排除 v0.5.0（延到下一版）。
理由：SA-200 驗收 FAIL（條件 #1 AC-200-01）係驗收環境問題，非實作缺陷亦非需求待釐清：沙盒未帶 proxy 憑證，模型端點 127.0.0.1:4000 回 HTTP 400 Authentication Error，ommd 未發出任何請求，與 REQ-200 渲染實作無關。SA-200 為 P0 最高優先（M2 插隊），其實作程式碼已合入 main 與 release/v0.5.0 @ 2cd2ab3（v0.5.0-rc.3 已部署），但因驗收環境未就緒導致 PM 重驗 FAIL。本號線不強行標 Done，延到下一版在具備 proxy 憑證的正確驗收環境中重新驗收。

回報：無 task PR（未派 dev-N，因非實作缺陷，無程式碼需修正）。

**Done：** SA-200-redo-pm-lead 已結案。裁決：排除 v0.5.0（延到下一版），不派 dev-N，無 task PR；已於本單 Reply 寫完裁決與理由，等具備 proxy 憑證的正確驗收環境重新驗收 AC-200-01（端點 127.0.0.1:4000）。
