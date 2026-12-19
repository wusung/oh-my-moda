**Task ID:** SA-117
**PR:** #362 https://github.com/wusung/oh-my-moda/pull/362
**分支：** SA-117-swe-20261786
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261786
**Head：** 8050d67725ae0c8dcf12ab07e9dcbc761dd9d016
**標題：** SA-117 Accept program (REQ-108)
**開立：** task_pr.py 2026-12-19 08:45:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-117
分支: SA-117-swe-20261786
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261786/oh-my-moda
派交付: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-117-swe-20261786.md

本次修正與原因:
PR #362 merge-guard FAIL（退回檔 handoff/SA-117-verify-fail.md）：crates/ 沒有任何改動，且 PR 說明未寫「**純文件：** 是」。本任務確實無程式碼缺口（accept-program [path]，REQ-108 / FR-108-01～04，NFR-108-01／02，AC-108-01～03 已於 main 實作，SA-086／SA-104 時代提交），屬純文件任務，不 fabricate 程式碼以湊 crates/ diff。本輪僅補派工筆記（docs/notes/swe/SA-117.md 2026-12-19 swe-20261788 節，記錄退回項目、根因、教訓），並在此說明標註「純文件：是」，重推同一張 PR 重新 review。

**純文件：** 是

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261786 log --oneline main..HEAD:
8050d6772 SA-117: PR #362 merge-guard 修正，補說明純文件任務（無 crates/ 變更）
9e109f381 SA-117: accept-program 已於 main 實作（REQ-108），補派工筆記與驗證紀錄

驗收條件:
- AC-108-01：執行 `claude accept-program /usr/bin/git` 後寫入允許清單（SHA-256、大小、路徑），端對端驗證通過。
- AC-108-02：`claude accept-program` 輸出最近變更的程式清單，格式易讀（依受理時間遞減）。
- AC-108-03：`claude accept-program --help` 顯示命令說明（clap 自帶）。
- FR-108-01～04、NFR-108-01／02 均有對應實作與單元測試（3 passed：accept_and_list_round_trip、nonexistent_path_errors_with_clear_message、empty_list_readable_when_no_program）。
- 本機 `cargo check --workspace --tests` 通過；`cargo test -p oh-my-moda-cli --bin ommd accept_program` 3 passed；`cargo test --workspace --no-fail-fast` 僅 main 上既有無關 flaky 互動測試 sa154_interactive_rendering 失敗（單獨執行 7 passed），與本分支無關。

不合併、不直接執行 gh，交由推進器開 review tab 與 pr-merge.sh 合併。

**已合入：** PR #362 3959b17d79ca533d1726fcf04327745c3ea2cb9b（pr_merge.py）
