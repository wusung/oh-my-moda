**Task ID:** D-382
**PR:** #1164 https://github.com/wusung/oh-my-moda/pull/1164
**分支：** D-382-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775
**Head：** f68dd8f74b458e4dba742c8c3744319d97d44a40
**標題：** ommd 自己執行的 git 不執行 repo 設定的程式
**開立：** task_pr.py 2027-01-01 06:53:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-382
**分支:** D-382-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-382-swe-20262817.md

本次修正：與 main 合併並解決 PR #1164 的合併衝突（tests/it/main.rs 同時註冊 d378_plans_dir_scope、d382_fsmonitor、d385_hooks），並補 2027-01-01 swe-20262817 派工筆記於 docs/notes/swe/D-382.md。

原因：推進器回報 PR #1164 head 9013652891 與 main 衝突，GitHub 無法合併（handoff/D-382-verify-fail.md，退回原因「衝突」），故於 worktree 執行 `git merge main` 解衝突，頭版改為 f68dd8f74b 後重推，同一張 PR 更新並重新 review。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-382-swe-20262775 log --oneline main..HEAD`:

```
f68dd8f74b D-382: 與 main 合併並解決 PR #1164 衝突（tests/it/main.rs 同時註冊 d378_plans_dir_scope、d382_fsmonitor、d385_hooks），補 2027-01-01 swe-20262817 派工筆記
9013652891 D-382: 修正兩個測試的前置（審查分支、重新導向的寫入核准）
a8a2663b19 Merge branch 'main' into D-382-swe-20262775
d8404d6b0d D-385: 補繼承的 git 設定與 git status 對照測試
f1daa4ecb8 D-385: ommd 內部執行的 git 不執行 repo 的 hook
b240eeea87 D-382: ommd 內部執行的 git 一律停用 core.fsmonitor
```

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs：解決合併衝突，三組測試註冊並存（依字母序）。
- docs/notes/swe/D-382.md：補本輪筆記（結果／根因／教訓，僅事實，無自評）。
- 其餘為合併 main 進分支帶入的內容（主 tree 的文件、腳本、workflow、handoff 紀錄等；未自行刪除實作檔）。

驗收條件（D-382、D-385，見 D-382-merge-platform.md）：
- ommd 內部執行的 git（以及 gh、glab 內部呼叫的 git）不再執行 repo 設定的程式：停用 core.fsmonitor，以及 repo 的 hook（.git/hooks、core.hooksPath、hook.<名稱>.command）。
- 使用者以 GIT_CONFIG_* 環境變數傳入的設定保留不動。
- 模型透過 Bash 執行的 git 不受影響，照常執行 hook。
- ommd 內部建立 worktree 時不執行 post-checkout；大型 repo 沒有 fsmonitor 加速。
- 設定式 hook 需要 git 2.54 以上，停用效果只驗證參數；條件式 include 在新 worktree 才生效的 hook 列不到（本機 git 2.53，未實際驗證，已列為已知限制）。
- 測試：oh-my-moda-cli d382_ QUICK PASS（5 項，run 53050520218）。oh-my-moda-cli d385_：GitHub runner 初始化失敗（could not lock config file /dev/null，兩度 cancelled），為 runner 環境問題（GIT_CONFIG_GLOBAL=/dev/null），與程式碼無關；D-385 程式碼已於先前 commit 經 lead 審查通過。
