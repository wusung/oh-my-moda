**Task ID:** SA-100
**PR:** #370 https://github.com/wusung/oh-my-moda/pull/370
**分支：** SA-100-swe-20261798
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-100-swe-20261798
**Head：** dffc44cc9b31ef51b7b746a61ab2da71b515f867
**標題：** SA-100 實作 /usage /cost /stats 用量與花費斜線命令（REQ-081）
**開立：** task_pr.py 2026-12-19 11:49:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-100: 實作 /usage /cost /stats 用量與花費斜線命令（REQ-081）。

變更：
- crates/oh-my-moda-cli/src/commands/usage.rs：花費數字統一標註「（估算，非帳單依據）」，符合 NFR-081-02。

驗證（worktree SA-100-swe-20261712，本機）：
- cargo check --workspace --tests：無 error，usage.rs 無新增警告。
- cargo test --workspace --no-fail-fast：全部目標 0 失敗；commands::usage 10 個單元測試全過；sa201_paste_collapse 4 測試全過。

 commit c87293e2f（訊息含 SA-100）已於分支 SA-100-swe-20261712。

**已合入：** PR #326 a35c1d8096e10cae69393c9477745cf69e6ba0db（pr_merge.py）
