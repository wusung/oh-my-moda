**Task ID:** D-301
**PR:** #871 https://github.com/wusung/oh-my-moda/pull/871
**分支：** D-301-swe-20262498
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-301-swe-20262498
**Head：** 0ecdada108a7984efebbfd63cc607f7259b270be
**標題：** 背景會話登記工作目錄時重試建目錄，避免競爭而漏登記
**開立：** task_pr.py 2026-12-27 03:06:20（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-301
**分支／worktree：** D-301-swe-20262498，/home/ubuntu/Workspace/oh-my-moda-wt/D-301-swe-20262498

**問題**：`--bg` 的父行程結束時會刪除它建立的空登記目錄，背景行程同時在登記。`create_dir_all` 看到目錄還在、確認時已被刪，回 `AlreadyExists`；原本只重試寫檔的 `NotFound`，因此直接放棄登記。結果：清理腳本可能刪掉背景會話使用中的目錄，`the_supervisor_registers_its_working_directory` 在 CI 偶發失敗（至少 5 次）。

**做法**：`register_in` 把建目錄與寫檔一起重試（`NotFound`、`AlreadyExists`），每次等 1 毫秒，最多 200 次；其他錯誤照舊立即回報。

**驗證**
- 抽出登記函式、一次刪除與一次登記同時發生：修正前 60000 次失敗 1204 次（全為 File exists）；修正後 60000 次失敗 0 次。
- 新增單元測試 `registering_survives_concurrent_removal_of_the_directories`。
- `cargo test -p oh-my-moda-cli --lib` 218 passed；sa104_background_flow、d187_background、d187_registry_dirs、d187_version_quiet 全過。
- 原本偶發失敗的測試重複 60 次，60 次通過。
- 完整 workspace 測試未在本機跑，由 CI 執行。

**已合入：** PR #871 0cdc7473a19ea2ecf4051290ea8dee41bc72b1f2（pr_merge.py）
