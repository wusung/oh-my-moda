**Task ID:** MAIN-DIRECT-9fdbd92
**From:** triage
**To:** lead
**Assignee:** lead
**Background:** main 的程式碼被非批次／非 task PR 方式變動：commit 9fdbd92「test: BOOT-3 A4 hook 改為自包含 fixture，不依賴本地 git-guard.sh 路徑」（2026-12-14 10:30，作者 wusung <twkoci@gmail.com），修改 oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs。依 skill reference/lifecycle.md §3，main 程式碼只由 task PR 經 pr-merge.sh 合入（或回退用的批次 batch-done.sh），不得直接提交到 main。
**Scope:** 判定 commit 9fdbd92 是保留還是 revert（revert 也走批次）。裁決寫在本檔 ## Reply。
**Acceptance Criteria:**
- 決定保留或 revert，並寫明理由於本檔 ## Reply
- 若保留：記錄違規，要求未來所有 main 變更必須經 task PR 經 pr-merge.sh 合入
- 若 revert：派 swe 開 revert 分支，經 batch-done.sh 批次合入 main
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-DIRECT-9fdbd92-triage.md
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/log --oneline -1 --format='%H %an %ae %ad %s' 9fdbd92 確認提交者與時間（已執行：wusung <twkoci@gmail.com>，2026-12-14 10:30:30）
2. Read /home/ubuntu/Workspace/oh-my-moda/show --stat 9fdbd92 確認改動範圍（已執行：1 file changed, 29 insertions(+), 19 deletions(-)，boot3_hooks.rs）
3. 裁決保留或 revert，理由寫入本檔 ## Reply
4. 若保留：記錄違規，通知所有角色未來 main 變更必須經 task PR
5. 若 revert：派 swe 開 revert 分支，經 batch-done.sh 合入 main
**Notes:** 不 fetch／pull／force。不直接改程式碼（triage §8.3 越權）。涉及權限、破壞性不可逆操作（改寫歷史、碰遠端）才【上報使用者】。
