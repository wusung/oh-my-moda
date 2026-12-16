**Task ID:** SA-083
**PR:** #209 https://github.com/wusung/oh-my-moda/pull/209
**分支：** SA-083-swe-20261492
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261492
**Head：** 054c502fc5bab4824fef8d9bc7a8d81295b67799
**標題：** Plugin command family（修正 lint 行數上限）
**開立：** task_pr.py 2026-12-16 18:25:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-083
Branch: SA-083-swe-20261492
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-083-swe-20261492/oh-my-moda
Dispatch: handoff/SA-083-swe-20261500.md

本次修正與原因：
PR #209（head 67b986d9）review agent FAIL（分類：實作缺陷）：install.rs 註冊去重比對 `p.name == name` 與儲存鍵 `display_name` 不一致，本地路徑重複 `ommd plugin install` 會 push 重複註冊條目，導致 `plugin list` 出現重複外掛，違反 AC-063-02 與合併單冒等宣稱（見 handoff/SA-083-verify-fail.md）。
修正：install.rs 去重比對改為 `p.name == display_name`，與 enable/disable/uninstall 的查詢鍵一致；同一本地路徑重複安裝時更新既有條目而非重複 push。
併同補充 docs/notes/swe/SA-083.md 之 `## 2026-12-16 swe-20261500` 筆記（結果／根因／教訓）。

git log --oneline main..HEAD：
054c502f SA-083: 修正 install.rs 註冊去重比對鍵為 display_name，避免本地路徑重複安裝時 push 重複條目
67b986d9 SA-083: 修正 args.rs 超過 lint 行數上限，補充 swe-20261497 筆記
c7ab58f7 SA-083 Plugin command family

驗證（本機）：
- cargo check --workspace --tests：通過（exit 0；僅既有警告）
- cargo test --workspace --no-fail-fast：通過（d018_input_echo 為互動式 PTY 環境偶發逾時，與本次修正無關，重跑 4/4 通過；CI 仍為最終判定）
- module_lint：args.rs 已於 67b986d9 壓至 800 行（≤ FILE_MAX 800），無新違規

驗收條件（REQ-063）：
- AC-063-01：`ommd plugin list` 退出碼 0，空清單正常輸出。
- AC-063-02：install 後 enabled；disable 後 disabled；enable 後復原。
- AC-063-03：含語法錯誤的 marketplace.json validate 失敗，輸出錯誤並非零退出。
- AC-063-04：`ommd plugin init` 後 `~/.claude/skills/<name>/` 存在且含合法 manifest。
- AC-063-05：uninstall 後 list 不再列出該外掛。

只修本任務的問題；未實作屬其他任務／阻塞於其他 REQ 的條件（本次無）。

**已合入：** PR #209 2efd8b9fcdc7c671c0cb2de480e1fab9620d1b3c（pr_merge.py）
