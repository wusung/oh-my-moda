**Task ID:** SA-058
**PR:** #162 https://github.com/wusung/oh-my-moda/pull/162
**分支：** SA-058-swe-20261399
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261399
**Head：** a0a25f99efabb7134f0dec7dbad44d74a8385e89
**標題：** SA-058 No chrome
**開立：** task_pr.py 2026-12-15 11:02:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-058 No chrome

Task ID: SA-058
Branch: SA-058-swe-20261399
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-058-swe-20261399
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-058-swe-20261399.md
Notes: docs/notes/swe/SA-058.md

`git log --oneline main..HEAD`:
a0a25f99 SA-058: --no-chrome 驗收通過，補交 swe 筆記

改了哪些檔與原因：
- docs/notes/swe/SA-058.md：新增 swe 筆記（結果、根因、教訓）。

--no-chrome 實作（REQ-058 / AC-058-01~03）已併入分支歷史（65d398e2）：clap `--chrome`/`--no-chrome` 旗標，`chrome_enabled()` = `chrome && !no_chrome`（`--no-chrome` 優先）；codebase 無 Chrome 瀏覽器介面啟動路徑，預設不啟動 Chrome，符合 FR-058-03。

驗收條件（tests/no_chrome.rs 三則 AC 整合測試皆通過）：
- AC-058-01：接受 --no-chrome 旗標（no_chrome_flag_is_accepted）。
- AC-058-02：`--chrome --no-chrome` 併用不被 clap 拒絕，--no-chrome 優先（chrome_and_no_chrome_together_are_accepted）。
- AC-058-03：未指定選項時行為不變（no_option_behaviour_unchanged）。

驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全區 0 失敗；`cargo test -p oh-my-moda-cli --test no_chrome`：3 passed, 0 failed。

**純文件：** 是
