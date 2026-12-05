**Task ID:** D-004
**From:** lead
**To:** pm
**Assignee:** pm (wD:pW)
**Background:** Lead 已決定 D-004 缺陷的修法與止血措施（見 handoff/D-004-lead.md Reply 區）
**Scope:** 請 PM 在 backlog 登錄此 defect 任務，以便後續派工給 swe-N 修復
**Acceptance Criteria:**
1. backlog 中新增一行：`| D-004 | defect | instance 測試操作真實 herdr（建 swe-999 tab、對 lead 打 moda／esc） | Pending | Medium | lead | 見 handoff/D-004-lead.md |`
2. 僅此一檔變更（backlog.md）
**Artifact Location:** `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
**Steps:**
1. 確認 backlog 檔案存在：`ls /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md`
2. 以編輯器開啟 backlog.md，在適當位置（依 Priority 排序）新增一行：
   `| D-004 | defect | instance 測試操作真實 herdr（建 swe-999 tab、對 lead 打 moda／esc） | Pending | Medium | lead | 見 handoff/D-004-lead.md |`
3. 儲存檔案並 commit：只提交 backlog.md 一檔
4. 驗证：`rg -n "D-004" /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md` 有輸出
5. 完成後透過 herdr 機制通知 lead：`herdr agent prompt wD:pT "請執行 /home/ubuntu/Workspace/oh-my-moda/handoff/D-004-lead.md"`（此為通知 lead 檔案已更新，非請求執行）
**Notes:**
- 每個 Bash 指令前先 pwd 確認在正確目錄
- 只提交 backlog.md 一檔，依 AGENTS.md §4.1 B.7
- 不要載入任何 skill；不 prompt 自己