**Task ID:** SA-049
**PR:** #317 https://github.com/wusung/oh-my-moda/pull/317
**分支：** SA-049-swe-20261698
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261698
**Head：** a7f5b1e05868488f930a06667080d7c89bf61065
**標題：** Redo 補寫 --replay-user-messages 驗收筆記（flush 與斷管修正已入 main，sa049_replay 3/3 通過）
**開立：** task_pr.py 2026-12-18 14:30:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-049
**分支:** SA-049-swe-20261698
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261698
**交接單:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261698/handoff/SA-049-swe-20261698.md
**Commits:** git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-20261698 log --oneline main..HEAD

a7f5b1e05 SA-049: Redo 補寫 2026-12-18 swe-20261698 驗收筆記（--replay-user-messages flush 與斷管修正已於 4d06be7f6 到位，sa049_replay 3/3 通過）

## 逐條對應退回原因的修正

驗收檔 docs/acceptance/SA-049.md（PM 判定 2026-12-18 12:37:54）：
- AC-049-01 ❌：`--replay-user-messages` 未將 stdin 原始訊息重新發送到 stdout。根因：default.rs `--print` 路徑 `print!` 重播後未 `io::stdout().flush()`；管線下 stdout 全緩衝，`std::process::exit(0/1)` 不刷新，重播內容被捨棄。修正：4d06be7f6 已加入 replay 寫入後立即 flush、process::exit 前 flush、斷管靜默忽略（已合入 main）。
- AC-049-02 ✅：無旗標時不重播，行為正確，無需修改。
- AC-049-03 ❌：大量輸入出現 broken pipe 導致 truncate。根因：無斷管（Broken Pipe）保護。修正：4d06be7f6 已以 `let _ =` 靜默忽略斷管錯誤（已合入 main）。

## 驗收條件

- AC-049-01：`echo "test input" | ommd --replay-user-messages --print "processing"` 輸出包含 "test input" 與 "processing" → 已通過（sa049_replay 3/3）
- AC-049-02：`echo "test input" | ommd --print "processing"` 輸出不包含 "test input" → 已通過
- AC-049-03：1000 字元輸入完整重播，無 truncated、無 broken pipe → 已通過

## 驗證結果

- `cargo check --workspace --tests`：通過
- `cargo test --test sa049_replay`：3/3 通過（AC-049-01/02/03）
- `cargo test --workspace --no-fail-fast`：sa201_paste_collapse 2 個既有 flaky 失敗（與本任務無關，貼上折疊功能）

**純文件：** 是（僅補寫 docs/notes/swe/SA-049.md 筆記，代碼修正 4d06be7f6 已入 main）

**已合入：** PR #317 9e154df5c1e3921225cc579638a31698eeff70be（pr_merge.py）

**已合入：** PR #317 9e154df5c1e3921225cc579638a31698eeff70be（pr_merge.py）
