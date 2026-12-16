**Task ID:** D-004
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Assignee:** pm（登錄 backlog 改 Redo）
**Background:** QA 抽審 D-004 判定 AUDIT FAIL（見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/qa/audit/D-004.md，commit 1b47d4ac）。AC3 未達成：`instance.rs` 未從 `.result.root_pane.pane_id` 取 pane_id，且無 fake 輸出單元測試覆蓋；AC2/AC4 因 cargo-gate 擋本機編譯，無法取得真實輸出，證據不足。需將 backlog D-004 列改 Redo（Source 維持 defect），並派新 swe-N 實作永久修復。
**Scope:** 將 backlog D-004 列 Status 由 Done 改 Redo（Source 維持 defect）；commit 只提交 backlog 一檔。新 swe-N 由 lead 隨後派工，依 handoff/D-004-lead.md Acceptance Criteria 實作永久修復，開 task PR。
**Acceptance Criteria:** backlog D-004 列 Status = Redo，Source 維持 defect；已 commit 到 main；新 swe-N 已指派並開 task PR。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-004-redo-pm.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md，找出 D-004 列（`| D-004 | defect | ... | Done | ...`）。
2. Edit 同檔：將 D-004 列 Status `Done` 改為 `Redo`（old_string 從步驟 1 Read 輸出逐字複製，取 1～3 行唯一片段）。
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "D-004: backlog 改 Redo（QA 抽審 FAIL，AC3 未達成）" -- oh-my-moda/docs/requirements/backlog.md`，貼 `git log -1 --stat`。
**Notes:** 不要載入任何 skill（例外：oh-my-moda-workflow 查流程規則）；不 prompt 自己；所有指令用 Bash tool 實際執行並貼真實輸出；改 repo 檔案用 Edit/Write（Edit 前必先 Read）；交接單絕對路徑；只提交 backlog 一檔，禁止 `git add -A`/`git commit -a`。

## Reply

**Done：** backlog D-004 列 Status 已由 Done 改為 Redo（Source 維持 defect），已 commit 到 main（commit c9a26d36，git log -1 --stat 如下）：

```
commit c9a26d369330200221c646afc52038324065dcda
Author: wusung <twkoci@gmail.com>
Date:   Wed Dec 16 10:13:42 2026 +0800

    D-004: backlog 改 Redo（QA 抽審 FAIL，AC3 未達成）

    Co-Authored-By: Claude Code <noreply@anthropic.com>

 oh-my-moda/docs/requirements/backlog.md | 2 +-
 1 file changed, 1 insertion(+), 1 deletion(-)
```

新 swe-N 之指派與開 task PR，由 lead 隨後依 handoff/D-004-lead.md Acceptance Criteria 執行，非本單 pm 職責範圍。
