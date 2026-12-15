**Task ID:** SA-073
**PR:** #164 https://github.com/wusung/oh-my-moda/pull/164
**分支：** SA-073-swe-20261401
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401
**Head：** cba67c384f24f1bb09e79db5de6a7e74de5523cc
**標題：** SA-073 Max tokens
**開立：** task_pr.py 2026-12-15 11:52:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-073
**分支:** SA-073-swe-20261401
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-073-swe-20261406.md

## 本次修正與原因
依 PM 釐清（2026-12-15 11:42，handoff/SA-073-verify-fail.md Reply 區）：
1. 移除分支上所有非 SA-073 的無關改動（verify-fail 所列 20 檔：docs/qa、docs/test-reports、docs/usage.md、handoff 合併／收尾單等，以及分支上再現的 handoff／docs 條目：PR-111-review、SA-201-round-limit-lead、SA-206 merge/verify-fail、SA-208-swe-20261407 等），僅保留 SA-073 本身的 --max-tokens 實作（args.rs、main.rs、max_tokens.rs、anthropic.rs、moda.rs）。
2. 錯誤訊息採純文字 `Error: invalid max-tokens value`（eprintln，exit 1），符合 FR-015-03 與 AC-015-02；NFR-015-02 與 AC-015-02 衝突，以 AC-015-02 為準，此錯誤為純文字例外，不改為 JSON 格式。
3. REQ-015-max-tokens.md：NFR-015-02 註記 "--max-tokens" 值驗證失敗的純文字錯誤為 AC-015-02 例外，消除需求矛盾。
4. docs/notes/swe/SA-073.md：補 2026-12-15 swe-20261406 筆記（結果／根因／教訓）。

dev 不做：不將錯誤訊息改為 JSON 格式（會導致 AC-015-02 失敗）；不保留非 SA-073 的無關檔改動。

## `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-073-swe-20261401 log --oneline main..HEAD`
cba67c38 Merge branch 'main' into SA-073-swe-20261401
0e2cb288 SA-073: 移除非本任務異動，僅保留 --max-tokens 實作；REQ-015-02 註記純文字例外
28878790 SA-073: 實作 --max-tokens 旗標（REQ-015）

## 驗收條件（REQ-015）
- AC-015-01：`ommd --max-tokens 50 --print "test"` 回應 token 數不超過 50，退出碼 0。
- AC-015-02：`ommd --max-tokens -5 --print "test"` 回報 `Error: invalid max-tokens value`，退出碼非 0。

## 本機驗證
- `cargo check --workspace --tests`：通過
- `cargo test --workspace --no-fail-fast`：全部通過（0 失敗）
- `scripts/py/module_lint.py`：MODULE-LINT OK

PR 保持開著，重推後同一張 PR (#164) 更新、重新 review；本輪結束：不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
