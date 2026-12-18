**Task ID:** SA-097
**PR:** #314 https://github.com/wusung/oh-my-moda/pull/314
**分支：** SA-097-swe-20261688
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-097-swe-20261688
**Head：** f0dbacc0eb6d5381b3638387c2612ed5738cf426
**標題：** SA-097 Vim mode 實作
**開立：** task_pr.py 2026-12-18 11:40:03（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-097 Vim mode 實作（REQ-077）

- 新增 oh-my-moda-ui 純 domain Vim 模態編輯引擎（vim_mode.rs），支援 INSERT／NORMAL／VISUAL 字元與行模式、導航（h/j/k/l/0/$/G）、x/p/J/u/.、VISUAL y/d/~ 與選取範圍。
- 測試置於子模組 vim_mode/tests.rs（22 測試皆通過），不碰既有大檔；以字母序在 ui lib.rs 註冊新模組。
- 設定區段（settings/vim.rs）與 omodd vim 子命令（commands/vim.rs）既有註冊維持不變。
- cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 全通過（0 失敗）。
- 模組化 lint MODULE-LINT OK，無新違規。

分支：SA-097-swe-20261688，commit f0dbacc0e。
