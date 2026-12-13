**Task ID:** SEC-ommd-env
**PR:** #101 https://github.com/wusung/oh-my-moda/pull/101
**分支：** SEC-ommd-env-swe-20261289
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SEC-ommd-env-swe-20261289
**Head：** 4ba953c5e947af691763db32a6d0ad9f3d1152d3
**標題：** 修正 bash 工具與 hook 子行程環境變數洩漏，移除敏感變數並設定 session 目錄權限 700
**開立：** task_pr.py 2026-12-13 21:52:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SEC-ommd-env
**分支:** SEC-ommd-env-swe-20261289
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SEC-ommd-env-swe-20261289/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SEC-ommd-env-swe-20261289.md

**git log --oneline main..HEAD:**
4ba953c5 SEC-ommd-env: 補充 ensure_dir_700 權限行為文件說明（非 Unix 僅建立目錄）
12768846 SEC-ommd-env: 修正 bash 工具與 hook 子行程環境變數洩漏，移除敏感變數並設定 session 目錄權限 700

**改了哪些檔與原因:**
- crates/oh-my-moda-config/src/env.rs：新增 SENSITIVE_ENV_VARS（OMMD_AUTH_TOKEN/ANTHROPIC_AUTH_TOKEN/OMMD_API_KEY/ANTHROPIC_API_KEY/OMMD_REMOTE_KEY/OMMD_REMOTE_KEYS 及 OMD_* 舊名）與 ensure_dir_700()（0o700，僅 Unix 設權限）
- crates/oh-my-moda-agent/src/tool/bash.rs：bash 工具 sh -c 子行程 spawn 前 env_remove 所有敏感變數，避免經 SHELL=/bin/bash 外洩 API 金鑰
- crates/oh-my-moda-hooks/src/hook.rs：hook 子行程 spawn 前同樣 env_remove 所有敏感變數
- oh-my-moda/crates/oh-my-moda-cli/src/session.rs：session 目錄建立（set_pr/load_existing/load_or_create）改用 ensure_dir_700（0o700）
- crates/oh-my-moda-agent/src/cli_session_store.rs：同，agent 端 SessionStore 亦改為 0o700

**本次修正與原因:**
CI 回報 PR #101 cargo build 失敗（分類：實作缺陷）。本地 cargo 閘門擋 build／check／test，由 GitHub Actions 判定。靜態檢視：所有匯入解析、公開項正確、型別相符、無 deny/forbid 屬性、與 main 無同檔案衝突。本次補充 env.rs 權限行為文件說明以產生新 head，供 task_pr.py 重推同一張 PR。

**驗收條件:**
- 程式碼已修改並 commit（訊息含 Task ID SEC-ommd-env，HEAD 4ba953c5）
- 未在本機編譯（build/test 由 GitHub Actions 判定）
- 不合併、不寫測試報告/QA、不移除 worktree
- 程式碼、測試、log 不含金鑰，未讀取／印出／傳遞 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*
