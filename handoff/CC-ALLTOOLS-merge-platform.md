**Task ID:** CC-ALLTOOLS
**PR:** #170 https://github.com/wusung/oh-my-moda/pull/170
**分支：** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh
**Head：** 2bc749e337e0f7b7c30352c83fada0025a2a837c
**標題：** 移除分支殘留 .sh，驗收腳本改為 Python（消除 bash new-file 違規）
**開立：** task_pr.py 2026-12-15 13:02:19（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## CC-ALLTOOLS swe -- --tools 未知工具名 fail-closed（AC-250-R04）修正重推

**Task ID:** CC-ALLTOOLS
**分支:** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh
**派工單:** handoff/CC-ALLTOOLS-swe-20261415.md
**Head commits (main..HEAD):**
```
2bc749e3 CC-ALLTOOLS: 分支不再含 .sh 驗收腳本，僅保留 scripts/py/cc-alltools.py，並補寫 swe 筆記
cb3a4dad CC-ALLTOOLS: 將驗收腳本改為 Python 並消除 bash new-file 違規
```

### 本次修正與原因

PR #169 review agent FAIL：PR 夾雜大量非 CC-ALLTOOLS 的其他任務異動（詳 handoff/CC-ALLTOOLS-verify-fail.md 原文）。此外分支頂端 e709c3a 再新增 oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh，導致 merge-guard bash_lint new-file 違規。

修正：
- 以 git reset 回到 cb3a4dad（merge-base e93b486c 的子），分支 tree 不再含任何 .sh；驗收腳本僅保留 scripts/py/cc-alltools.py（Python 3，標準庫，shebang `#!/usr/bin/env -S python3 -I`），符合 scripts.md「撰寫新腳本：預設 Python」。
- crates/ 改動僅 args.rs、main.rs、tests.rs（--tools 未知工具名 fail-closed，+65 −0）。
- 補寫 docs/notes/swe/CC-ALLTOOLS.md 筆記（## 2026-12-15 swe-20261415：結果／根因／教訓）。
- 本 PR 僅含 CC-ALLTOOLS 相關異動，不夾雜其他任務文件。

### 驗收條件（CC-ALLTOOLS qa 驗收，REQ-250）

```
$ cargo check --workspace --tests   -> Finished，無新錯誤（僅預先存在警告）
$ cargo test --workspace --no-fail-fast -> 全數測試 0 failed
$ python3 -I scripts/py/bash_lint.py $(git merge-base main HEAD) HEAD --repo . --brief 5 -> BASH-LINT OK 2
$ bash scripts/merge-guard.sh CC-ALLTOOLS-qa-acceptance-sh main -> GUARD PASS (crates/ +65 −0)
$ python3 -I scripts/py/cc-alltools.py <沙盒> <ommd> -> QA-ACCEPTANCE OK (R01/R03/R04-1/R04-2)
```

未合併、不直接執行 gh；合併由 pr-merge.sh / 推進器依 merge-guard、CI、review 判定。
