**Task ID:** CC-ALLTOOLS
**PR:** #170 https://github.com/wusung/oh-my-moda/pull/170
**分支：** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh
**Head：** 9d5e5c9a3daa4744d312f4a356006759a6d608ee
**標題：** CC-ALLTOOLS --tools 未知工具名 fail-closed（AC-250-R04）修正；驗收腳本改為 Python 並重推 task PR
**開立：** task_pr.py 2026-12-15 14:32:43（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## CC-ALLTOOLS swe -- --tools 未知工具名 fail-closed（AC-250-R04）修正重推

**Task ID:** CC-ALLTOOLS
**分支:** CC-ALLTOOLS-qa-acceptance-sh
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/CC-ALLTOOLS-qa-acceptance-sh
**派工單:** handoff/CC-ALLTOOLS-swe-20261424.md

### 本次修正與原因

接續多輪 PR 檢查失敗（詳 handoff/CC-ALLTOOLS-verify-fail.md）：merge-guard「crates/ 沒有任何改動（程式碼任務沒有程式碼）」；新增 bash 驗收腳本觸發 bash_lint new-file FAIL；review agent 判定 PR 夾雜大量非 CC-ALLTOOLS 他任務異動；分支與 main 衝突。本分支以 `git merge main` 與 main 對齊（不 rebase），`git diff main...HEAD --stat` 僅剩 6 個 CC-ALLTOOLS 檔，不夾雜他任務 handoff／docs，亦無新增 .sh：

- crates/oh-my-moda-cli/src/args.rs：新增 `validate_tools_arg` 與 `VALID_TOOL_NAMES`（--tools 未知工具名 fail-closed，REQ-250 AC-250-R04；首次模型呼叫前 exit 2，訊息列有效名稱）
- crates/oh-my-moda-cli/src/main.rs：解析參數後呼叫 `validate_tools_arg`，失敗時將訊息印至 stderr 並 exit 2
- crates/oh-my-moda-cli/src/tests.rs：新增 `validate_tools_arg` 單元測試 2 案
- scripts/py/cc-alltools.py：CC-ALLTOOLS qa 驗收腳本（Python 3，僅標準庫，shebang `#!/usr/bin/env -S python3 -I`；符合 scripts.md「撰寫新腳本：預設 Python」，取代 .sh 驗收腳本）
- docs/notes/swe/CC-ALLTOOLS.md：補 `## 2026-12-15 swe-20261424` 結果／根因／教訓
- handoff/CC-ALLTOOLS-swe-20261410.md：本任務 lineage 派工單紀錄

crates/ 淨改動 +65 −0，無 crates/ 外 .rs 異動、無刪除他人程式碼，非純文件任務。

### Head commits (main..HEAD)

```
9d5e5c9a CC-ALLTOOLS: 本地驗收全通過（cargo check/test、bash_lint、merge-guard 皆通過），補 2026-12-15 swe-20261424 筆記
15141a10 CC-ALLTOOLS: 補 2026-12-15 swe-20261420 筆記（docs/notes/swe/CC-ALLTOOLS.md），PR #170 本機驗收全通過
15318e45 Merge branch 'main' into CC-ALLTOOLS-qa-acceptance-sh
bb2d6a56 CC-ALLTOOLS: 合併 main 解決 PR #170 與 main 衝突；cargo check/test、bash_lint、merge-guard 通過；補 2026-12-15 swe-20261419 筆記
9a5a85ad Merge branch 'main' into CC-ALLTOOLS-qa-acceptance-sh
c9656c8e CC-ALLTOOLS: 同步 main，PR tree 淨改動僅含 CC-ALLTOOLS 檔，並補 2026-12-15 swe-20261418 筆記
2bc749e3 CC-ALLTOOLS: 分支不再含 .sh 驗收腳本，僅保留 scripts/py/cc-alltools.py，並補寫 swe 筆記
cb3a4dad CC-ALLTOOLS: 將驗收腳本改為 Python 並消除 bash new-file 違規
```

### 本機驗收（CI 仍為最終判定，使用者 2026-12-14）

- `cargo check --workspace --tests` → Finished，無新錯誤（僅預先存在警告）
- `cargo test --workspace --no-fail-fast` → 全數子套件 0 failed（d018 終端 echo 測試於負載下曾 flaky，與本任務檔無關且該檔未異動）
- `python3 -I scripts/py/bash_lint.py $(git merge-base main HEAD) HEAD --repo . --brief 5` → BASH-LINT OK 4
- `bash scripts/merge-guard.sh CC-ALLTOOLS-qa-acceptance-sh main` → GUARD PASS CC-ALLTOOLS-qa-acceptance-sh（crates/ +65 −0）

未合併、不移除 worktree、不直接執行 gh、不 prompt platform；合併由 pr-merge.sh / 推進器依 merge-guard、CI、review 判定。
