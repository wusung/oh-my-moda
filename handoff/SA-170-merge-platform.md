**Task ID:** SA-170
**PR:** #1181 https://github.com/wusung/oh-my-moda/pull/1181
**分支：** SA-170-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-170-swe-20262775
**Head：** b80d2d1a80c83a38689faaf44c011215a1baec4d
**標題：** 互動模式結束時印出接續會話的指令
**開立：** task_pr.py 2027-01-01 16:49:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-170
**分支:** SA-170-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-170-swe-20262775
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-170-swe-20262931.md

本次修正與原因：PR #1181 與 main 衝突退回（SA-170-verify-fail.md：「分支 `SA-170-swe-20262775` 的 PR #1181 與 main 衝突（head 8ef4559d2…），GitHub 無法合併」）。在 worktree 內先後執行 `git merge main` 三次（main 在合併間被 pump 自動化持續前進，故需重複合並直到 main 成為 HEAD 祖先），全部解衝突並提交（不 rebase，不 force，不另開 PR）；唯一 SA-170 相關衝突檔 `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs` 以 `mod sa170_resume_hint;` 依字母序註冊，不保留主線的 `// sa170` 註記。併入 `docs/notes/swe/SA-170.md` 第 2027-01-01 swe-20262931 筆記（退回項目、根因、教訓）。只修本任務的問題；未實作「屬其他任務／阻塞於其他 REQ」的條件（此處無）。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-170-swe-20262775 log --oneline main..HEAD`：
```
b80d2d1a80 Merge branch 'main' into SA-170-swe-20262775
397378c1e9 Merge branch 'main' into SA-170-swe-20262775
b642642291 Merge branch 'main' into SA-170-swe-20262775
172c1ce87e SA-170: 合並 main 並解決 PR #1181 衝突
ab11299853 SA-170: Ctrl-D 雙發直接分開送鍵，不等快速結束提示
754a9e3a2c SA-170: Ctrl-D 雙發分開送鍵，避免第二個位元組遺失
8ef4559d25 SA-170: 沒有結束時在單行訊息指出按鍵
717c15f1b8 SA-170: 測試分兩次送 Ctrl+C
a67b9cd4e8 SA-170: 使用說明與做法紀錄
02fe08a306 SA-170: 互動模式結束時印出接續會話的提示
ea8cc1598d SA-170: 接續會話提示的整合測試
```

改了哪些檔與原因：
- `oh-my-moda/crates/oh-my-moda-cli/src/resume_hint.rs` + `resume_hint/tests.rs` + `tests/it/sa170_resume_hint.rs`：SA-170 接續會話提示的實作與測試（此分支既有，合併保留）。
- `tests/it/main.rs`：衝突解決，註冊 `sa170_resume_hint` 測試模組。
- `docs/notes/swe/SA-170.md`：補 2027-01-01 swe-20262931 筆記。
- 其餘與 main 比較的異動（docs/usage.md、commands/default.rs、interactive/*、lib.rs、turn_interrupt.rs、handoff/*.md 等）：此分支與 main 合併時併入的既有內容，非本輪新增行為。

驗收條件（REQ-170 / SA-170-merge-platform.md）：
- 互動模式結束時，最後印出接續會話的指令：
  ```
  Resume this session with:
  ommd --resume <會話 ID>
  ```
- 沒送過訊息的執行、`--no-session-persistence`、背景會話與 `-p` 時不印；恢復會話後沒送訊息就離開，也不印。
- 命令名稱由 `CLAUDE_CODE_RESUME_HINT_COMMAND` 環境變數指定（英數字、`_`、`-`；不合格顯示 `ommd`）；設定檔的 `env` 不能設定它。
- 結束碼不變。

驗證：`git merge main` 解衝突後 commit（main 已成為 HEAD 祖先）；`quick_test.py test oh-my-moda-cli sa170_` QUICK PASS（7 項通過，run 53115001285：https://github.com/wusung/oh-my-moda/actions/runs/53115001285）。
