**Task ID:** CC-ALLTOOLS
**PR:** #170 https://github.com/wusung/oh-my-moda/pull/170
**分支：** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh
**Head：** 15318e45c366e0125f6c5ed586216510d436a9db
**標題：** 合併 main 解決與 main 衝突；cargo check/test 通過；補 2026-12-15 swe-20261419 筆記
**開立：** task_pr.py 2026-12-15 13:42:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## CC-ALLTOOLS swe -- 合併 main 解決與 main 衝突，PR tree 淨改動僅含 CC-ALLTOOLS 檔（重推 PR #170）

**Task ID:** CC-ALLTOOLS
**分支:** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh
**派工單:** handoff/CC-ALLTOOLS-swe-20261419.md

### 本次修正與原因

PR #170 先後因 merge-guard BASH-LINT FAIL（新增 tests/acceptance/CC-ALLTOOLS.sh .sh new-file 違規）、review agent FAIL（PR 夾雜大量非 CC-ALLTOOLS 他任務異動）與與 main 衝突被退回，驗收檔 handoff/CC-ALLTOOLS-verify-fail.md 將三者分類均為實作缺陷。

修正：
- 在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh 以 `git merge main`（不 rebase）解決與 main 衝突；merge commit 9a5a85ad。
- `git diff main..HEAD --stat` 僅剩 6 個 CC-ALLTOOLS 檔：docs/notes/swe/CC-ALLTOOLS.md、oh-my-moda/crates/oh-my-moda-cli/src/{args.rs,main.rs,tests.rs}、oh-my-moda/handoff/CC-ALLTOOLS-swe-20261410.md、scripts/py/cc-alltools.py；不夾雜他任務 handoff／docs。
- 驗收腳本僅保留 scripts/py/cc-alltools.py（Python 3，標準庫，shebang `#!/usr/bin/env -S python3 -I`），分支不含新增 .sh，符合 scripts.md「撰寫新腳本：預設 Python」。
- crates/ 改動僅 args.rs、main.rs、tests.rs（--tools 未知工具名 fail-closed，REQ-250 AC-250-R04，+65 −0）。
- docs/notes/swe/CC-ALLTOOLS.md 尾補 `## 2026-12-15 swe-20261419` 結果／根因／教訓，引用 handoff/CC-ALLTOOLS-verify-fail.md 原文。

### Head commits (main..HEAD)
```
bb2d6a56 CC-ALLTOOLS: 合併 main 解決 PR #170 與 main 衝突；cargo check/test、bash_lint、merge-guard 通過；補 2026-12-15 swe-20261419 筆記
9a5a85ad Merge branch 'main' into CC-ALLTOOLS-qa-acceptance-sh
c9656c8e CC-ALLTOOLS: 同步 main，PR tree 淨改動僅含 CC-ALLTOOLS 檔，並補 2026-12-15 swe-20261418 筆記
2bc749e3 CC-ALLTOOLS: 分支不再含 .sh 驗收腳本，僅保留 scripts/py/cc-alltools.py，並補寫 swe 筆記
cb3a4dad CC-ALLTOOLS: 將驗收腳本改為 Python 並消除 bash new-file 違規
```

### 本機驗收（CI 仍為最終判定）
- `cargo check --workspace --tests` → Finished，無新錯誤（僅預先存在警告）
- `cargo test --workspace --no-fail-fast` → 全數測試 0 failed
- `python3 -I scripts/py/bash_lint.py $(git merge-base main HEAD) HEAD --repo . --brief 5` → BASH-LINT OK 2
- `bash scripts/merge-guard.sh CC-ALLTOOLS-qa-acceptance-sh main` → GUARD PASS (crates/ +65 −0)

### 驗收條件（CC-ALLTOOLS qa 驗收，REQ-250）
```
$ cargo check --workspace --tests   -> Finished，無新錯誤（僅預先存在警告）
$ cargo test --workspace --no-fail-fast -> 全數測試 0 failed
$ python3 -I scripts/py/bash_lint.py $(git merge-base main HEAD) HEAD --repo . --brief 5 -> BASH-LINT OK 2
$ bash scripts/merge-guard.sh CC-ALLTOOLS-qa-acceptance-sh main -> GUARD PASS (crates/ +65 −0)
```

未合併、不直接執行 gh；合併由 pr-merge.sh / 推進器依 merge-guard、CI、review 判定。
