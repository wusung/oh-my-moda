**Task ID:** SA-117
**PR:** #362 https://github.com/wusung/oh-my-moda/pull/362
**分支：** SA-117-swe-20261786
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261786
**Head：** 9e109f38101094dcfd9cff032dc620201d710d48
**標題：** SA-117 Accept program (REQ-108)
**開立：** task_pr.py 2026-12-19 08:04:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-117
分支: SA-117-swe-20261786
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261786/oh-my-moda
派交付: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-117-swe-20261786.md

本次修正與原因:
accept-program [path]（REQ-108 / FR-108-01～04，NFR-108-01～02，AC-108-01～03）已於 main 實作（SA-086／SA-104 時代提交），本分支無程式碼缺口，不 fabricate 空 commit。僅補交付筆記 docs/notes/swe/SA-117.md 記錄調查與驗證結果，以滿足 commit 與開 task PR 門檻。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-117-swe-20261786/oh-my-moda log --oneline main..HEAD:
9e109f381 SA-117: accept-program 已於 main 實作（REQ-108），補派工筆記與驗證紀錄

驗收條件:
- AC-108-01：執行 `claude accept-program /usr/bin/git` 後寫入允許清單（SHA-256、大小、路徑），端對端驗證通過。
- AC-108-02：`claude accept-program` 輸出最近變更的程式清單，格式易讀（依受理時間遞減）。
- AC-108-03：`claude accept-program --help` 顯示命令說明（clap 自帶）。
- FR-108-01～04、NFR-108-01／02 均有對應實作與單元測試（3 passed）。
- 本機 `cargo check --workspace --tests` 與 `cargo test -p oh-my-moda-cli accept_program` 均通過；`cargo test --workspace --no-fail-fast` 僅 main 上既有無關 flaky 互動測試失敗（單獨執行皆通過），與本分支無關。

不合併、不直接執行 gh，交由推進器開 review tab 與 pr-merge.sh 合併。
