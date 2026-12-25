**Task ID:** D-256
**PR:** #785 https://github.com/wusung/oh-my-moda/pull/785
**分支：** D-256-swe-20262376
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-256-swe-20262376
**Head：** db1323cc02fdae5fdf9d0484f65837c4a0888cb4
**標題：** D-256: 執行 rm 時攔截家目錄與系統目錄
**開立：** task_pr.py 2026-12-26 03:33:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
實作 REQ-328（目標 v0.12.0）：ommd 執行的命令以名稱執行 `rm` 時，先檢查展開後的實際路徑；目標是家目錄或系統目錄就整個不執行，其他情況原樣交給真正的 `rm`。

## 本次修正（交接單 `handoff/D-256-swe-20262445.md`）

- 退回原因：PR #785 與 main 衝突（`handoff/D-256-verify-fail.md` 重驗段，head 63974e232，分類：實作缺陷）。
- 做法：`git merge main`（未 rebase、未 force），分三次合入：
  - `8e3c67aea`（現行 main）的衝突：`oh-my-moda/crates/oh-my-moda-agent/src/tool/bash.rs` `invoke`，取 main 的 `crate::exec_cwd::current()`（D-284），保留 `current_dir` 寫法。
  - 先前合入點（`572c1f6dc`）的衝突 `skills.rs`、`config/src/lib.rs` 維持上一輪解法。
- 合入後以 `git merge-tree --write-tree HEAD main` 確認無衝突（exit 0，main `dc0268d86`）。
- 未實作的退回項目：無。退回檔未列「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件。

## 驗證

- `cargo check --workspace --tests`：exit 0（`Finished`）。
- `cargo test --workspace --no-fail-fast`：4699 passed、12 failed、11 ignored。
- 失敗集合（12 個，皆為 PTY 互動測試，單獨重跑仍失敗）：`d114_git_matrix`（2）、`d155_subcommand_typeahead`（8）、`d258_secret_echo`（1）、`sa314_bash_output`（1）。**與本 PR 無關：** 在 main `8e3c67aea` 的乾淨 worktree 以同一組 target 重跑，失敗集合相同（12 個）。本 PR 未修改這些測試或其所測路徑，依「只修本任務的問題」不處理，請 lead 另排。

## 本 PR 的既有做法（沿用，未變）

- `ommd` 把自己的複本放在 `~/.ommd/rm-guard/<版本-雜湊>/rm`，命令的 `PATH` 最前面加上該目錄；`main()` 第一步只檢查引數。
- 以裝置與 inode 比對；家目錄由程式自己的路徑得出。
- 這項檢查用來避免誤刪，**不是安全邊界**。

## 驗收條件

見 `handoff/D-256-merge-platform.md`；尚未驗證項目（macOS AC-328-16、noexec 檔案系統）與 NFR-328-01 時間上限的低負載量測，留待 rc 驗證。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** lead 技術排序（2026-12-24）：與 #786（D-187）在 `main.rs`、與 #783（D-145）在 `skills.rs`、`config/src/lib.rs` 衝突。先合那兩張，本張一次解完衝突再合，避免另外兩張各重審一次。解除條件（lead 2026-12-25 更新）：#786 已關閉（由 #804 取代），改為 #783、#804 都合入 main，由 lead 移除本行。
