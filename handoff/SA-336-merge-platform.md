**Task ID:** SA-336
**PR:** #958 https://github.com/wusung/oh-my-moda/pull/958
**分支：** SA-336-swe-20262585
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-336-swe-20262585
**Head：** 0f5b4d036b787bae939cbd9a372ead956ffd1ae7
**標題：** SA-336: 沙箱網路隔離（批次 1）— 網路命名空間、proxy、seccomp、工具結果說明
**開立：** task_pr.py 2026-12-29 11:01:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-336 沙箱網路隔離（批次 1）。

## 本次修正（PR #958 CI 第三項失敗，0f5b4d036）

- d280_command_guard：`net/launcher.rs` 原直接 `Command::new`。改用 `sensitive_command(program)`，緊接 `.envs(std::env::vars_os())`，再設 proxy 變數。註解說明原因：啟動程式環境已由 ommd 在啟動 bwrap 前移除金鑰，`sensitive_command` 會再移除一次，故補回目前環境，行為與未隔離網路時相同。未把 `launcher.rs` 加進例外清單。

## 前次修正（cd7ad427e）

- lint：`merge_candidates` 沙箱三段搬到 `layer_merge/sandbox.rs::strip_project_sandbox`，順序與條件不變；未調高 `module-baseline.json`。
- windows-build：`unsupported.rs::prepare` 補第 4 個參數 `PermissionMode`。
- 先併 main（`cb213851d`），無衝突。

## 測試（GitHub）

| 組別 | run | 結果 |
|---|---|---|
| `oh-my-moda-config d280_` | 52437131528 | 2 passed |
| `oh-my-moda-cli sa336_` | 52437327966 | 13 passed，1 ignored |
| `oh-my-moda-config --lib sandbox` | 52436229124 | 42 passed（前次） |
| `oh-my-moda-config --lib layer_merge` | 52436401918 | 82 passed（前次） |
| `oh-my-moda-cli sa317_` | 52436749207 | 12 passed（前次） |

`module_lint.py`：MODULE-LINT OK 1242。

## 內容

沙箱網路隔離（bwrap `--unshare-net`、啟動程式與 SCM_RIGHTS listener、proxy、seccomp 過濾、工具結果說明）。詳見先前 PR 說明與 `docs/usage.md` 沙箱一節。

### lead 實測（2026-12-29，CI 執行檔 `0f5b4d036`，已解除暫緩）

- NFR-073-01：off／on 中位數 25.6／33.3 ms，差 7.7 ms，其中 bwrap 本身 6.2 ms，ommd 額外 1.5 ms（上限 20 ms；114／114 次成功）。
- AC-073-13：on 組 unix 連線 0 次，unix、dgram、io_uring 都是 `ERR 1`，socketpair 可用，proxy 可連、直連失敗。對照 off 組全部可連。
- 執行檔 sha256 `f0508e780471385863079d143f5048d975175c2def998fe1b2195723ba932e7d`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #958 be91c5416c001dea949a2a63b563dfd3f94150fa（pr_merge.py）
