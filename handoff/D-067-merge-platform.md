**Task ID:** D-067
**PR:** #572 https://github.com/wusung/oh-my-moda/pull/572
**分支：** D-067-swe-20262143
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262143
**Head：** d5d662ce66f17814746a03a00fff9017f91e9100
**標題：** D-067: default/acceptEdits ReadOnly 僅在工作目錄內放行，範圍外回 Prompt
**開立：** task_pr.py 2026-12-21 19:13:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-067
分支: D-067-swe-20262143
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262143/oh-my-moda
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/D-067-swe-20262143.md

git log --oneline main..HEAD:
d5d662ce6 D-067: 修正 PR lint 失敗，把 decide 矩陣測試移出 permission/tests.rs
59fcdb307 D-067: default/acceptEdits ReadOnly 僅在工作目錄內放行，範圍外回 Prompt

本次修正與原因：
PR #572 CI lint 失敗（run 50745922510，job=lint）。本機以 CI 同樣指令 `python3 -I scripts/py/module_lint.py --base "$(git merge-base main HEAD)"` 重現 FAIL 2，皆由 D-067 本身讓兩個 baseline 內項目調高所致（CI --base 拒絕基準調高）：
- permission/tests.rs：baseline 906 -> 985（D-067 把 decide_readonly_outside_working_dirs_matrix 矩陣測試直接塞進已超標的大測試檔）。
- decide()：baseline 108 -> 120（D-067 新增 ReadOnlyOutsideWorkingDirs 分支，使單一函式超過 100 行上限）。

修法（不改行為）：
- 把 decide_readonly_outside_working_dirs_matrix 從 permission/tests.rs 移到 permission/scope/tests.rs（該檔未超標，與同樣的 D-067 read/glob 測試同檔），使 permission/tests.rs 回到 baseline 906。
- 把 decide 的 RuleDecision::Unmatched 分支提取為 decide_unmatched 輔助函式，使 decide 回到 108 行（<= 100 上限）。
- docs/notes/swe/D-067.md：新增本輪筆記（退回項目、根因、教訓）。

本機驗證（均通過）：
- python3 -I scripts/py/module_lint.py --base "$(git merge-base main HEAD)" -> MODULE-LINT OK 506
- cargo check --workspace --tests -> Finished，0 error
- cargo test --workspace --no-fail-fast -> 全部 ok，0 failed

驗收條件（維持不變）：
- default（manual）與 acceptEdits 下 ReadOnly（read／glob／grep）只在 cwd／--add-dir／permissions.additionalDirectories 內自動放行，範圍外回 Prompt；plan 模式同理（REQ-153）。
- auto 維持 cwd 外唯讀放行（REQ-289 OQ-5）。
- --help PERMISSIONS 段同步改寫。
- 補測試：cwd 內外 ReadOnly、add-dir 內放行、deny 規則命中仍擋。
- cargo check --workspace --tests 與 cargo test -p oh-my-moda-config --no-fail-fast 通過；commit 訊息含 D-067；以 task_pr.py open D-067 開 task PR（不直接執行 gh）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
