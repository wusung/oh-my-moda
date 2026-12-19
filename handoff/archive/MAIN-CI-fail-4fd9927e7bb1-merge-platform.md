**Task ID:** MAIN-CI-fail-4fd9927e7bb1
**PR:** #377 https://github.com/wusung/oh-my-moda/pull/377
**分支：** MAIN-CI-fail-4fd9927e7bb1-swe-20261810
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-4fd9927e7bb1-swe-20261810
**Head：** 246aab3b52abbf260f9a2923697a226f87daccc8
**標題：** 驗證 autocompact 測試暫存檔名唯一性已修正（SA-100），無程式碼變更
**開立：** task_pr.py 2026-12-19 14:07:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** MAIN-CI-fail-4fd9927e7bb1
**分支：** MAIN-CI-fail-4fd9927e7bb1-swe-20261810
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/MAIN-CI-fail-4fd9927e7bb1-swe-20261810
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-4fd9927e7bb1-verify-fail.md

**本次修正與原因：**
退回項目 `ommd::commands::autocompact::tests::show_window_default_when_no_settings`（CI NEWFAIL，build-test job；verify-fail：`FAILED ommd::commands::autocompact::tests::show_window_default_when_no_settings`）。

實作核對：
- `crates/oh-my-moda-cli/src/commands/autocompact/tests.rs` 的 `test_path()` 已以 `AtomicU64` 單調序號命名暫存檔（`ommd-autocompact-test-{threadId}-{n}.json`，SA-100，042fec1d7），與 main 相同。
- `cargo test -p oh-my-moda-cli --lib`：57 通過、0 失敗（含目標測試 `show_window_default_when_no_settings`、`set_percent_writes_settings`）。
- `cargo test --workspace --no-fail-fast`：其餘 crate 全綠；僅 `d018_input_echo`、`sa154_interactive_rendering` 的互動式／PTY 測試失敗（約 20 秒逾時，本機為無終端機環境），與 main 相同，屬環境限制且非本任務範圍，依退回檔步驟 7 不修。

**結論：** 退回檔所述「測試暫存檔僅以執行緒 ID 命名，CI 平行碰撞」缺失在現有原始碼中不再存在（SA-100 已併入 main）；無程式碼變更，僅提交筆記 `docs/notes/swe/MAIN-CI-fail-4fd9927e7bb1.md`（與修正同一 commit，246aab3b5）。
**純文件：** 是

**`git log --oneline main..HEAD`：**
246aab3b5 MAIN-CI-fail-4fd9927e7bb1: 驗證 autocompact 測試暫存檔名唯一性已修正（SA-100，042fec1d7），無程式碼變更

**驗收條件：** `cargo check --workspace --tests` 編譯通過；`cargo test --workspace --no-fail-fast` 目標測試通過；CI 仍為最終判定。不合併、不直接執行 gh、不 prompt platform；推進器之後關本 tab。

**已合入：** PR #377 9a27a96116398809b3ea454533b48f82297daa4d（pr_merge.py）

**封存註記：** MAIN-CI-fail-4fd9927e7bb1 作廢，移 handoff/archive/（lead，2026-12-19）。
原因：分支 MAIN-CI-fail-4fd9927e7bb1-swe-20261810 已透過 PR #377 合入 main（merge commit 9a27a9611，修正 commit 246aab3b5），本地無對應 worktree、無本地分支（僅 remotes/origin/…，不操作遠端參照）。依 MERGE-UNKNOWN-procedure-lead.md Step 4 判定作廢，歸檔至此；餘下程式碼修正（SA-100 AtomicU64 暫存檔名）已與 main 同步，無待合併之 diff。
