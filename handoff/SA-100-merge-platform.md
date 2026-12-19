**Task ID:** SA-100
**PR:** #385 https://github.com/wusung/oh-my-moda/pull/385
**分支：** SA-100-swe-20261817
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20261817
**Head：** 3a166700b49852fba29ba7dbd420d34e903f2e7b
**標題：** SA-100: Usage command /usage /cost /stats (REQ-081)
**開立：** task_pr.py 2026-12-19 17:14:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-100: Usage command /usage /cost /stats（REQ-081）

將 usage.rs 重構為純函式回傳 String，支援斜線命令複用；實作 /usage /cost /stats 用量與花費指令。

- 從 main 重開 worktree（分支 SA-100-swe-20261817），HEAD 291e06bd9。
- 合入 main（merge 3a166700b），同步 PR #383（SA-103 autocompact 測試修復）與 PR #384。
- cargo check --workspace --tests：Finished，無錯誤。
- cargo test --workspace --no-fail-fast：全部 crate 測試通過，0 failed。
- 依 coordinator 指示：head 未變、CI 不會自動重跑，故 merge main 後重推 task_pr.py open SA-100。

不合併、不直接執行 gh、不移除 worktree；推進器開 review tab 審查。

**已合入：** PR #385 b0855107bea8363c5d6ec6351e9d9e42da120991（pr_merge.py）
