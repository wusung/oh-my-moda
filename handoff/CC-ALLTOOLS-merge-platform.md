**Task ID:** CC-ALLTOOLS
**PR:** #169 https://github.com/wusung/oh-my-moda/pull/169
**分支：** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh
**Head：** e709c3a00e49b68a022b25779ef79b583d989955
**標題：** CC-ALLTOOLS: --tools 未知工具名 fail-closed，驗收腳本改為 Python（消除 bash new-file 違規）
**開立：** task_pr.py 2026-12-15 12:53:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## CC-ALLTOOLS swe — --tools 未知工具名 fail-closed（AC-250-R04）修正重推

**Task ID:** CC-ALLTOOLS
**分支:** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh
**派工單:** handoff/CC-ALLTOOLS-swe-20261413.md
**Head commits (main..HEAD):**
```
cb3a4dad CC-ALLTOOLS: 將驗收腳本改為 Python 並消除 bash new-file 違規
```

### 本次修正與原因

merge-guard 第 5 項 bash_lint 因 commit 2c838e2a 新增 `tests/acceptance/CC-ALLTOOLS.sh`（new-file）而 FAIL。該違規位於分支歷史中，單純追加刪除 commit 無法消除（bash_lint 逐 commit 檢查 committer date ≥ 生效時間的每個 commit）。

修正：
- 將驗收腳本改寫為 `scripts/py/cc-alltools.py`（Python 3，標準庫，shebang `#!/usr/bin/env -S python3 -I`），符合 scripts.md「撰寫新腳本：預設 Python」。
- 刪除 `tests/acceptance/CC-ALLTOOLS.sh`。
- 新增 `docs/notes/swe/CC-ALLTOOLS.md` 筆記（結果／根因／教訓）。
- 以 `git reset --soft` 到 merge-base 將 history 壓為單一不新增 `.sh` 的 commit，保留 fd501ce9 的 `--tools` 未知工具名 fail-closed 實作（args.rs、main.rs、tests.rs）。

### 驗收條件（CC-ALLTOOLS qa 驗收，REQ-250）

```
$ cargo check --workspace --tests   -> Finished，無新錯誤（僅預先存在警告）
$ cargo test --workspace --no-fail-fast -> 全數測試 0 failed
$ python3 -I scripts/py/bash_lint.py $(git merge-base main HEAD) HEAD --repo . --brief 5 -> BASH-LINT OK
$ bash scripts/merge-guard.sh CC-ALLTOOLS-qa-acceptance-sh main -> GUARD PASS (crates/ +65 −0)
$ python3 -I scripts/py/cc-alltools.py <沙盒> <ommd> -> QA-ACCEPTANCE OK (R01/R03/R04-1/R04-2)
```

未合併、不直接執行 gh；合併由 pr-merge.sh / 推進器依 merge-guard、CI、review 判定。
