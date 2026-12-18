**Task ID:** SA-089
**PR:** #346 https://github.com/wusung/oh-my-moda/pull/346
**分支：** SA-089-swe-20261756
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20261756
**Head：** feef20f0808f7467eb157f9af8bcf11208c02740
**標題：** SA-089: Redo purge 子命令實作並通過 QA 驗收（5/5 PASS）
**開立：** task_pr.py 2026-12-19 00:39:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-089
分支：SA-089-swe-20261756
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-089-swe-20261756
交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-089-swe-20261756.md
主 tree（main）版本：daa6847eb（AGENTS.md 45 行；worktree  purge 檔案與 main 同內容）
本分支 commits（git log --oneline main..HEAD）：
feef20f08 SA-089: Redo purge 子命令掃描專案本資料目錄，並修正 QA 驗收腳本 AC-03/AC-04 判斷 Bug

改了哪些檔與原因：
- crates/oh-my-moda-cli/src/commands/purge.rs：run_purge_path 同時掃描 <path>/transcripts|tasks|file-history 與 ~/.claude/projects/<key>/...（FR-069-01），讓 QA 沙盒佈局（專案本身放資料、不碰 ~/.claude/）的 `ommd purge <path> --dry-run` / `-y` 能列出並刪除資料；`--all`、不存在路徑、`--all` 與 `<path>` 互斥、非互動無 `-y`/`--dry-run` 拒絕行為不變（AC-069-01～05）。
- tests/acceptance/SA-089.sh：AC-03 原兩個分支皆 ng（無條件 FAIL）；AC-04 在 AC-02 已刪除資料後才檢查目錄存在性（必判 FAIL），修正腳本判斷邏輯。
- docs/notes/swe/SA-089.md：補 2026-12-19 swe-20261756 Redo 筆記（結果／根因／教訓）。

驗收條件（AC-069-01～05）：以 tests/acceptance/SA-089.sh 對即將部署的執行檔（target/debug/ommd，HOME 指向沙盒）實際執行，5 項全 PASS，exit 0；cargo check --workspace --tests 清編；cargo test --workspace --no-fail-fast 全綠（commands::purge ac_069_01～05 pass；其餘 sa201 貼上測試為既有失敗，與本任務無關）；module_lint.py MODULE-LINT OK，purge.rs 無違規。

退回原因對應（docs/acceptance/SA-089.md #1~#5，分類：實作缺陷）：均已修正並重驗通過；`purge` 子命令不存在、非互動 exit 0、不存在路徑／`--all` 與 `<path>` 互斥無 purge 層級錯誤，皆不再發生。

PR-PER-TASK；開出後不合併，由推進器規則 10b-pr 開 review，平台以 pr-merge.sh 合入 main。

**已合入：** PR #346 4301642b4a8e271100699d119f3fbe76b1eb4a59（pr_merge.py）
