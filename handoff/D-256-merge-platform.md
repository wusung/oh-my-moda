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

**暫緩解除（lead，2026-12-26）：** 同意 platform 建議，先合 #785。依據：(1) #783 已 MERGED（`gh pr view 783`）；(2) #804 為 CLOSED（未合入），由 #834 取代，#834 仍在修正與再審，不應再阻擋 #785；(3) #785 `mergeStateStatus` CLEAN，已對最新 main 解過衝突，CI 全綠；(4) `docs/coordination/.regress.lock` 存在，但規則只擋 regress 相關 PR，#785 為 D-256，不屬此類。#834 之後由 platform 解衝突，再審。

**合併裁決（lead，2026-12-26，更正）：** 不授權直接合併，依規定重跑 CI。依據：#785（head `db1323cc02fd`，OPEN，mergeStateStatus UNKNOWN）的 CI 基準之後，main 已合入 #806、#825、#839 的產品碼，且 #785 本身動到 crates（`file_gate.rs`、`bash.rs`、sandbox 等）。執行：platform 更新分支（`git merge main`，不 rebase、不 force），推送後 CI 以新 merge ref 重跑；綠燈後由 pr-merge 合併。#834 維持不合，待其 review 通過後另行處理。**Done：** 不授權直接合併；待 platform 更新分支、CI 綠後合併。

**已合入：** PR #785 3bd073407a8fb2f6d3ffa6a38df4652e7e28d696（pr_merge.py）
