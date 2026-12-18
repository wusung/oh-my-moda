**Task ID:** D-020
**PR:** #357 https://github.com/wusung/oh-my-moda/pull/357
**分支：** D-020-swe-20261775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261775
**Head：** 0d762e6b276c0a58c03587f05c6e8db69e032e24
**標題：** Redo 確認 D-020 UTF-8 輸入修法已就緒於 main，無 crates/ 程式碼缺口
**開立：** task_pr.py 2026-12-19 04:10:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-020
**分支：** D-020-swe-20261775
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261775
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-020-swe-20261775.md
**Head：** `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261775 log --oneline main..HEAD`
```
0d762e6b2 D-020: Redo 確認 D-020 UTF-8 輸入修法已就緒於 main（commit 94bd91f1），crates/ 無程式碼缺口；line_input/tests.rs 四單元測試與 cargo test --workspace 全通；QA 實測 FAIL 原因為部署建 78bf1e5c 未包含修法，非程式缺陷。補重驗筆記。
```

## 改了哪些檔與原因
- `docs/notes/swe/D-020.md`：追加 `## 2026-12-19 swe-20261775 Redo` 筆記（結果、根因、教訓，僅寫事實，引用驗收檔原文）。
- `crates/`：無任何改動。D-020 修法（commit 94bd91f1：`crates/oh-my-moda-cli/src/line_input.rs` `read_until(b'\n')`＋`from_utf8_lossy`、tty 警告＋`Skip`、非 tty 回錯 exit 1、best-effort `enable_iutf8()`；`interactive.rs` 啟動呼叫 `enable_iutf8()`、迴圈以 `next_stdin_line(render::interactive())`、`Skip` 回到提示符）已合入 main，HEAD == main == 7b091058e，本 Redo 無程式碼缺口。

## 驗收條件（對照 docs/acceptance/D-020.md）
- #1 互動模式非法 UTF-8 輸入不得終止 session：程式碼層已達成（tty 警告並丟棄、回到提示符）；QA 實測 ❌ 係因部署建 78bf1e5c 未包含修法，過期判定。
- #2 啟動 best-effort tcsetattr 設 IUTF8，失敗不致命：程式碼層 `enable_iutf8()` 已存在；QA 實測 ❌ 同上原因。
- #3 --print／非 TTY 對非法 UTF-8 維持明確報錯不吞：✅（`ommd rc=125`）。

`cargo check --workspace --tests`：exit 0。
`cargo test --workspace --no-fail-fast`：全部通過，0 失敗（含 `line_input` 四單元測試、ommd bin 179）。

**純文件：** 是（crates/ 淨改動為 0，不含程式碼變動；部署與重驗屬 platform／PM 職責）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #357 e36286ede78ef1ad8d72cee6cdcfd1e52d1b12b3（pr_merge.py）
