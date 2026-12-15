**Task ID:** SA-073
**PR:** #164 https://github.com/wusung/oh-my-moda/pull/164
**分支：** SA-073-swe-20261401
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401
**Head：** a8f0c975d7d9890bf2979cfacdaf47ea297ab7de
**標題：** SA-073 Max tokens
**開立：** task_pr.py 2026-12-15 12:10:34（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-073
**分支:** SA-073-swe-20261401
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-073-swe-20261406.md

## 本次修正與原因
依 PM 釐清（2026-12-15 11:42，handoff/SA-073-verify-fail.md Reply 區）：
1. 移除分支上所有非 SA-073 的無關改動（docs/qa、docs/test-reports、docs/usage.md、handoff 合併／收尾單，以及再現的 handoff 條目：CC-ALLTOOLS-merge-platform、PR-165-review、SA-206 merge/verify-fail、SA-208 round-limit-lead 等），僅保留 SA-073 本身的 --max-tokens 實作（args.rs、main.rs、max_tokens.rs、anthropic.rs、moda.rs）與 REQ-015-max-tokens.md 純文字例外註記。
2. 錯誤訊息採純文字 `Error: invalid max-tokens value`（eprintln，exit 1），符合 FR-015-03 與 AC-015-02；NFR-015-02 與 AC-015-02 衝突，以 AC-015-02 為準，此錯誤為純文字例外，不改為 JSON 格式。
3. REQ-015-max-tokens.md：NFR-015-02 註記 "--max-tokens" 值驗證失敗的純文字錯誤為 AC-015-02 例外，消除需求矛盾。
4. docs/notes/swe/SA-073.md：補 2026-12-15 swe-20261409 筆記（結果／根因／教訓）。

dev 不做：不將錯誤訊息改為 JSON 格式（會導致 AC-015-02 失敗）；不保留非 SA-073 的無關檔改動。

## `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401 log --oneline main..HEAD`
a8f0c975 SA-073: 移除其他任務 handoff 異動，僅保留 SA-073 相關檔
9214e278 SA-073: 移除非本任務無關異動，僅保留 --max-tokens 實作
af093895 SA-073: 移除非本任務異動，僅保留 --max-tokens 實作；純文字錯誤訊息符合 AC-015-02
cba67c38 Merge branch 'main' into SA-073-swe-20261401
0e2cb288 SA-073: 移除非本任務異動，僅保留 --max-tokens 實作；REQ-015-02 註記純文字例外
28878790 SA-073: 實作 --max-tokens 旗標（REQ-015）

## 驗收條件（REQ-015）
- AC-015-01：`ommd --max-tokens 50 --print "test"` 回應 token 數不超過 50，退出碼 0。
- AC-015-02：`ommd --max-tokens -5 --print "test"` 回報 `Error: invalid max-tokens value`，退出碼非 0。

## 本機驗證
- `cargo check --workspace --tests`：通過（僅既有未使用 import 警告，非錯誤）
- `cargo test --workspace --no-fail-fast`：d018_input_echo 為環境 flaky（PTY/時序，與 --max-tokens 無關；單獨重跑 3 次皆 4 passed），其餘全部通過
- `scripts/py/module_lint.py`：MODULE-LINT OK

PR 保持開著，重推後同一張 PR (#164) 更新、重新 review；本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
