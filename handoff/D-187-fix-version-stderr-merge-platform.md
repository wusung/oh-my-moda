**Task ID:** D-187-fix-version-stderr
**PR:** #845 https://github.com/wusung/oh-my-moda/pull/845
**分支：** D-187-fix-version-stderr-swe-20262463
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-187-fix-version-stderr-swe-20262463
**Head：** 33e833c50f8c7df80a8db33bb974e52108281432
**標題：** 修正 D-187 合入後的部署回歸：--version 多出 stderr 警告
**開立：** task_pr.py 2026-12-26 09:51:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
修正 D-187 合入後的部署回歸（main 393ce77 deploy FAIL）

**根因：** `proc_privacy::start()` 在 `--version` 也呼叫 `enroll()`；無 HOME 時 `enroll()` 印 Warning 到 stderr，deploy 的 `2>&1` 合併輸出第一行即警告，版號比對失敗。

**變更：**
- (A) `--version`、`--help` 不登記工作目錄：`proc_privacy::start()` 只隱藏行程；新增 `register_cwd()`，於 `--version` 判斷之後呼叫（`--help` 由 clap 於其前結束）。
- (B) 無 HOME（且無絕對路徑的 XDG_STATE_HOME）時 `enroll()` 直接返回，不印警告；有 HOME 但寫入失敗的警告保留。
- 未改 `active_registry.rs` 的登記格式、`on_enter`、0700／0600、masking；未改 deploy 腳本。
- 新增 `crates/oh-my-moda-cli/tests/d187_version_quiet.rs`（3 項）。

**驗證：**
- `cargo test -p oh-my-moda-cli --test d187_version_quiet`：3 passed, 0 failed。
- `cargo check --workspace --tests`：Finished（僅既有 dead_code 警告）。
- `cargo test --workspace --no-fail-fast`：4784 passed, 0 failed（exit 0）。
- deploy 同款 bwrap 實跑（HOME 未設，`--unshare-all`，`2>&1`）輸出：

```
0.1.0 (oh my jet)
```
exit=0；stderr 為空。

**已合入：** PR #845 46185a5349033de0653ee333181616ef91e343d4（pr_merge.py）
