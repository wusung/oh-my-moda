**Task ID:** SA-058
**PR:** #197 https://github.com/wusung/oh-my-moda/pull/197
**分支：** SA-058-swe-20261467
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261467
**Head：** 66b30fff1a1dd6dc5c01aba6e4ced083b84d4473
**標題：** Redo SA-058 --no-chrome：原始碼已符合 REQ-058，驗收失敗歸因於部署二進位舊版
**開立：** task_pr.py 2026-12-16 14:07:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Redo SA-058 --no-chrome 驗收退回

Task ID: SA-058
Branch: SA-058-swe-20261467
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261467
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-058-swe-20261467.md
Notes: oh-my-moda/docs/notes/swe/SA-058.md

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261467 log --oneline main..HEAD`:
66b30fff SA-058: Redo --no-chrome 驗收退回歸因於部署二進位 78bf1e5c 舊版，原始碼已實作並通過 cargo check／test，補交 swe 筆記

退回原因（docs/acceptance/SA-058.md）：
AC-058-01/02/03 三項於部署二進位 78bf1e5c 以 `error: unexpected argument '--no-chrome' found` rc=2 終止；PM 判定 ACCEPTANCE FAIL（實作缺陷，2026-12-16 12:14:52）。

本輪修正（逐條對應退回原因）：
- 原始碼端：無需修改。crates/oh-my-moda-cli/src/args.rs 已含 `--chrome`/`--no-chrome`（`chrome_enabled()` = `chrome && !no_chrome`，--no-chrome 優先；commit 65d398e2，PR #162 已合入 GitHub 35f56920）；crates/oh-my-moda-cli/tests/no_chrome.rs 三則 AC 整合測試已就緒。
- 驗收失敗歸因於部署二進位 78bf1e5c 為舊版建置，未包含 main 實作（deployed.json tasks 欄位不含 SA-058），屬平台部署問題，非原始碼缺陷，不在本輪實作範圍。

驗收條件（源碼端已滿足，tests/no_chrome.rs 三例皆通過）：
- AC-058-01：接受 --no-chrome 旗標（no_chrome_flag_is_accepted）。
- AC-058-02：`--chrome --no-chrome` 併用不被 clap 拒絕，--no-chrome 優先（chrome_and_no_chrome_together_are_accepted）。
- AC-058-03：未指定選項時行為不變（no_option_behaviour_unchanged）。

驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全區 0 失敗；`cargo test -p oh-my-moda-cli --test no_chrome`：3 passed, 0 failed。

**純文件：** 是

**已合入：** PR #197 3b34a750497b7cf42e08123b5b83968ae093cebf（pr_merge.py）
