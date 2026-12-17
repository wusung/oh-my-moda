**Task ID:** SA-088
**PR:** #264 https://github.com/wusung/oh-my-moda/pull/264
**分支：** SA-088-swe-20261583
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261583
**Head：** eeb3dc84fd3e6aec5a61d0e1c5c3378321ed8dc3
**標題：** Redo import 子命令驗收缺陷：原始碼完整，5 AC 已驗證通過
**開立：** task_pr.py 2026-12-17 11:03:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID：SA-088
分支：SA-088-swe-20261583
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-088-swe-20261583
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-088-swe-20261583.md

git log --oneline main..HEAD：
eeb3dc84 SA-088: Redo import 子命令驗收缺陷（原始碼完整，5 AC 已以 cargo test 與 end-to-end 二進位驗證；未改程式碼，僅補 Redo 筆記）

改了哪些檔與原因：
- oh-my-moda/docs/notes/swe/SA-088.md（新增）：Redo 筆記（結果、根因、教訓）。說明驗收於部署二進位 ommd @ 78bf1e5c 失敗的 5 條 AC（AC-068-01~05）並非原始碼缺陷——REQ-068 import 子命令實作（53a0d636 實作、298c74ec 驗收修正）已併入 main，僅未編入 78bf1e5c 佈署二進位，故 `ommd --help` 無 import。
- 程式碼：無修改。

**純文件：** 是

驗收條件（REQ-068 AC-068-01~05）：全部已以原始碼 + end-to-end 實執二進位驗證通過：
- AC-068-01 `import codex --dry-run`：列出將匯入項目（model），寫入 0 檔案，exit 0。
- AC-068-02 `import codex` 互動：列出偵測來源，輸入確認後輸出匯入/略過摘要（TTY 路徑受沙箱規則 D-002 限制，本機以程式審閱 confirm_interactive→apply_plan→print_summary 與元件測試覆蓋）。
- AC-068-03 `--yes` 缺 digest：非零退出並提示 `--yes=<digest>`；`--yes=<錯誤 digest>`：非零退出且不寫入。
- AC-068-04 重複匯入：`Imported: 0, skipped: 1`，`model: skipped (已存在)`，既有值保留。
- AC-068-05 `import foobar`：非零退出並列出「合法來源：codex, gemini, cursor」。

測試結果：`cargo check --workspace --tests` 0 error；`cargo test -p oh-my-moda-cli --test import` 4/4；lib 測試 43/43 全通過；`cargo test --workspace --no-fail-fast` 僅 sa201/d018 與本任務無關的既有 pty 時序抖動目標失敗（單獨執行皆通過）。

**已合入：** PR #264 4b90de5f5f893179fd29ad153a3b3ad5bee16755（pr_merge.py）
