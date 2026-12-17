**Task ID:** SA-083
**PR:** #255 https://github.com/wusung/oh-my-moda/pull/255
**分支：** SA-083-swe-20261564
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261564
**Head：** 5affb11b8727e2c9b183e20f1c80619ef869ab3d
**標題：** 修正 plugin validate/init/uninstall 達標 REQ-063 驗收條件
**開立：** task_pr.py 2026-12-17 09:42:24（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-083
分支：SA-083-swe-20261564
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261564
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-083-swe-20261575.md

git log --oneline main..HEAD：
5affb11b SA-083: 修正 CI lint shellcheck SC1073/SC1072，解除 PR #255 阻擋
65e9d752 SA-083: 本地以 CI 參數重驗 head 142de772，並補 swe-20261572 筆記
142de772 SA-083: 解決與 main 的合併衝突並重新驗證（修正 PR #255 退回）
7e76fbc4 SA-083: 修正 plugin validate/init/uninstall 使其達標 REQ-063 驗收條件

改了哪些檔與原因：
- oh-my-moda/tests/acceptance/SA-083.sh：移除第 75 行訊息字串內的反引號 `init <name>`，消除 shellcheck SC1073／SC1072（CI lint run 49950375610 job=lint 阻擋點，見 handoff/SA-083-verify-fail.md「重驗：PR #255 CI FAIL（run 49950375610）」原文）。
- oh-my-moda/docs/notes/swe/SA-083.md：補 `## 2026-12-17 swe-20261575` 節（結果／根因／教訓）。

本次修正與原因：
- CI lint run 49950375610（job=lint）於 head 65e9d752 被擋：shellcheck 步驟於 tests/acceptance/SA-083.sh:75 SC1073/SC1072 失敗，exit 1，合入 main 前擋下。本機驗證：shellcheck -S warning -f gcc oh-my-moda/tests/acceptance/SA-083.sh → EXIT=0；bash -n → OK；cargo check --workspace --tests → EXIT=0；module_lint --base $(git merge-base main HEAD) → MODULE-LINT OK 204（僅 SHRINK，非違規）。CI build-test 與 clippy 在此 head 上已通過（僅警告）。windows-build 的 6 個錯誤集中於 crates/oh-my-moda-agent/src/auth/store.rs（std::os::unix::fs::PermissionsExt，Unix 專屬 API），與本分支未碰的程式碼無關，且 ci.yml 註記該 job 不擋合併。

驗收條件（REQ-063，以 target/debug/ommd 實測）：
- AC-063-01：`ommd plugin list` 退碼 0，空清單正常輸出「No plugins installed」。
- AC-063-02：install 後 list 顯示 enabled；disable 後狀態變 disabled；enable 後復原 enabled。
- AC-063-03：含語法錯誤的 marketplace.json 執行 `validate <path>`，輸出語法錯誤位置並以非零退出碼結束。
- AC-063-04：`ommd plugin init my-test-plugin` 後 `~/.claude/skills/my-test-plugin/` 存在且含合法 manifest。
- AC-063-05：`ommd plugin uninstall <name>` 後 list 不再列出，且技能目錄已移除。

注意：CI 仍為最終判定。

**已合入：** PR #255 aa298d423b9350a8cfe3df8c1bf0abcc076596cf（pr_merge.py）
