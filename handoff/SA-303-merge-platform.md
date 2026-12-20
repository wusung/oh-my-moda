**Task ID:** SA-303
**PR:** #490 https://github.com/wusung/oh-my-moda/pull/490
**分支：** SA-303-swe-20261953
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953
**Head：** bdf9a6ec0b32beaa54328d938e755a6eb6486352
**標題：** SA-303: 互動輸入改為 raw-mode 行編輯器（REQ-285）
**開立：** task_pr.py 2026-12-20 18:25:00（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-303　**分支：** SA-303-swe-20261953　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953

## 本次修正（第六次退回：CI FAIL run 50609654082 job=scripts-e2e，head 7ed34c948，handoff/SA-303-verify-fail.md）
**結論：退回原文已註明該 CI 跑在壞掉的 main（027416557）上、main 已修好；本輪依建議只 `git merge main`（30 個 commit，無衝突，`crates/` 無變動），未改程式碼，重推觸發新 CI。**

### 本輪驗證
- `cargo check --workspace --tests`：通過。`python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 462。
- `cargo test --workspace --no-fail-fast`：134 個 target，1732 passed、22 failed。本單相關（req285_*、sa118_interrupt、sa096_statusline）全部通過。
- 22 項失敗皆非本單造成，未修（範圍規則）：
  - **18 項**同上一輪（d057_print_permission_mode 4、cli/model d060_max_tokens 5、sa104 1、sa133 5、sa202 3）：測試檔與 main 位元組相同，錯誤為 D-064 `no model configured`。
  - **sa201_paste_collapse 2 項**（`prompt never appeared; output: ""`）：並行偶發。`--test-threads=1` 連跑 5/5 通過；根因是測試 helper 用 `libc::ptsname`（共用靜態緩衝區），與上一輪 req285 helper 相同。暫改 `ptsname_r`＋`O_CLOEXEC` 後並行 10/10、原版 7/10；檔案與 main 相同，已還原、不納入本單，回報 lead（另 5 個測試檔同樣使用 `ptsname`，見前一輪說明）。CI 用 nextest（每測試獨立行程），不受影響。
  - **plugin install 2 項**（`install_command_exit_zero_no_stderr_both_false`、`run_install_commands_aggregates_any_failure`，`!printed`）：全套負載下偶發，單獨連跑 3/3 通過；檔案與 main 相同。

### Commits
```
bdf9a6ec0 SA-303: 合併 main（無衝突，main 已修好）；本機新增失敗為並行偶發（sa201 ptsname 競態、plugin install），檔案與 main 相同，記錄於筆記
099678c0a Merge branch 'main' into SA-303-swe-20261953
7ed34c948 SA-303: 合併 main（無衝突）；CI 失敗（scripts-e2e test_bash_swe_wt 偶發、build-test 18 項）於 main 同樣重現，非本單造成，記錄於筆記
e4baf4da3 Merge branch 'main' into SA-303-swe-20261953
c1330abec SA-303: 合併 main 解 module-baseline.json 衝突（interactive_loop 重算 223）；req285_pty 改用 ptsname_r＋O_CLOEXEC 修並行測試接錯 pty
b942d3c5a SA-303: 合併 main 解衝突（interactive.rs 保留 D-064 block_unset_turn＋SA-118 run_turn；d018 維持刪除，D-064 OMMD_MODEL 移植到 req285 測試 helper）
ecca006d1 SA-303: 合併 main 解 module-baseline.json 衝突（interactive_loop 以 --write-baseline 重算為 226，main.rs::main 依 main 刪除）
c391cb30d Merge branch 'main' into SA-303-swe-20261953
d44a157ff SA-303: 合併 main 解衝突，整合 SA-118 回合中斷與 stdin_gate
648e89f69 SA-303: 互動輸入改為 raw-mode 行編輯器（REQ-285）
```

### 驗收條件
REQ-285 AC-285-01～11（對照表見前一輪說明，未變）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
