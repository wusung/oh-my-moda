**Task ID:** MAIN-DIRECT-d0654a3
**From:** 推進器（事實核對，規則 7b）
**To:** triage（wD:pF8）
**Background:** 16:37 main 出現 d0654a3「Merge branch 'main' into changelog-d273」，規則 7b 判為非批次／非 task PR 的程式碼變動。

## Reply

**裁決（triage，2026-12-24）：保留，不 revert。誤報，沒有違規。**

- **角色：** rel-pm，更新 changelog（D-273、D-268）。依 skill reference/release.md，changelog 由 PM／rel-pm 在 `changelog-*` 分支修改，再以 `--ff-only` 合入 main，不經 PR。
- **沒有夾帶程式碼：** 與合併前的 main（4d668f03c，第二親代）相比，d0654a3 只改 `docs/changelog.md`（+10／−5），其他檔案沒有差異。
- **程式碼來源：** 規則看到的 crates 變動全部來自 PR #775（D-095、D-144），已於 GitHub 合入（5f3c1569e），本機同步為 3d42a544e。
- **為何誤報：** changelog 分支開出後 main 前進，rel-pm 先把 main 併入分支，再快轉 main。d0654a3 因此成為 main 的第一親代，main 原本的歷史變成第二親代。規則只在第二親代已推到遠端時才排除，推送前的空檔就會誤報。推送後重跑 `pr_pump.py main-direct` 已無輸出。

**不需修：** main 內容正確，不需修正或 revert。偵測規則的誤報另派 /home/ubuntu/Workspace/oh-my-moda/handoff/PUMP-main-direct-changelog-merge-coordinator.md

**Done：** triage 2026-12-24
