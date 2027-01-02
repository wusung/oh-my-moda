**Task ID:** SA-170
**PR:** #1181 https://github.com/wusung/oh-my-moda/pull/1181
**分支：** SA-170-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-170-swe-20262775
**Head：** a37a567fadc10524698f1bd250c15ab6f6ad53d6
**標題：** 互動模式結束時印出接續會話的指令
**開立：** task_pr.py 2027-01-02 15:22:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-170
**分支:** SA-170-swe-20262775
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-170-swe-20262775
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-170-swe-20262970.md

本次修正與原因：PR #1181 與 main 衝突（head 8a2fa8d57f，GitHub 無法合併；SA-170-verify-fail.md「分支 `SA-170-swe-20262775` 的 PR #1181 與 main 衝突（head 8a2fa8d57f…），GitHub 無法合併」）。在 worktree 內執行 `git merge main`（不 rebase、不 force，不另開 PR），唯一衝突檔 `oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`：採用 main 端的 `background::stop_all()`（SA-191 背景任務停止重構），並保留 SA-170 的 `oh_my_moda_cli::resume_hint::print(no_hint)` 列，兩者併存。CI 失敗項 `sa170_resume_hint::every_way_out_prints_it_unless_the_session_is_not_kept`（run 53115338971，base run 53096499553 PASS）判為 PTY/時序 flaky，重跑 run 53265257341 QUICK PASS（7 項，2.76 s），無程式邏輯缺陷，故本輪無程式碼行為修改。與本輪修正同一 commit（a37a567fad）補筆記 `docs/notes/swe/SA-170.md` 2027-01-02 swe-20263093 節。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-170-swe-20262775 log --oneline main..HEAD`：
```
a37a567fad SA-170: git merge main 解決 PR #1181 與 main 衝突
8a2fa8d57f SA-170: swe-20262970 筆記與 CI flaky 說明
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
- `oh-my-moda/crates/oh-my-moda-cli/src/commands/default.rs`：解決與 main 的合併衝突；`background::stop_all()`（main 端 SA-191）與 SA-170 `resume_hint::print` 並存。
- `docs/notes/swe/SA-170.md`：補本輪筆記（與修正同一 commit a37a567fad）。
其餘與 main 比較的異動為 `git merge main` 併入的主線既有內容，非本輪新增行為；只修本任務的問題。

驗收條件（REQ-170 / SA-170-merge-platform.md）：
- 互動模式結束時，最後印出接續會話的指令：
  ```
  Resume this session with:
  ommd --resume <會話 ID>
  ```
- 沒送過訊息的執行、`--no-session-persistence`、背景會話與 `-p` 時不印；恢復會話後沒送訊息就離開，也不印。
- 命令名稱由 `CLAUDE_CODE_RESUME_HINT_COMMAND` 環境變數指定（英數字、`_`、`-`；不合格顯示 `ommd`）；設定檔的 `env` 不能設定它。
- 結束碼不變。

驗證：`git merge main` 解衝突後 commit（a37a567fad，工作樹清）；`quick_test.py test oh-my-moda-cli sa170_` QUICK PASS（7 項，run 53265257341：https://github.com/wusung/oh-my-moda/actions/runs/53265257341）。
