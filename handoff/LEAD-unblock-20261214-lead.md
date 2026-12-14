**Task ID:** LEAD-unblock-20261214
**From:** coordinator
**To:** lead
**Assignee:** lead
**Priority:** P1
**Background:**
- 使用者 2026-12-14（經 chat）：「繼續做 omda 吧！」。
- lead 19:00 停在 done 並請示「如需依 backlog 順序重派 SA-213 swe，請指示」。依 AGENTS.md 產品原則，技術做法與派工排序由 lead 自行裁決，不請示使用者或 coordinator。
- swe-20261316（SA-216）回報功能已在 main、分支無變更（/home/ubuntu/Workspace/oh-my-moda/handoff/SA-216-swe-20261316.md 結論段），等 lead 結案，仍佔 swe 名額。
- round-limit 已裁決續做、卻仍在排隊的 PR：#108 #109 #111 #113 #114 #119（#108 已等約 13.6h）。
**Scope / Steps:**
1. 結案 SA-216：核對 main 已有 `--include-partial-messages`（REQ-214）的實作與測試（rg 原始碼與測試名稱，貼輸出）；成立 → backlog 標 Done（或依 roles.md lead 表的狀態），在 SA-216-swe-20261316.md 的 ## Reply 寫「**結案：**…」；關 swe-20261316 tab 釋放名額，worktree 交 wt-cleanup。
2. 依 backlog 優先序**自行**重派排隊中的 PR（含 SA-213），不得再請示；名額不足時依 roles.md 搶佔規則，以等待最久、優先序最高者先。每張的裁決寫在該 PR 紀錄或對應交接單 ## Reply。
3. 完成後在本檔 ## Reply 列：結案的任務、派出的 swe（label／TaskID）、仍排隊者與原因。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/LEAD-unblock-20261214-lead.md
**Notes:** context 若不足，先把進度寫入本檔 Reply 再繼續；狀態一律以交接單為準。

## Reply
