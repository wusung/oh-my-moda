**Task ID:** SEC-ommd-env
**PR:** #101 https://github.com/wusung/oh-my-moda/pull/101
**分支：** SEC-ommd-env-swe-20261289
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SEC-ommd-env-swe-20261289
**Head：** 12768846a7d772ca5bd07c8ac56cf996639b31c6
**標題：** SEC-ommd-env: 修正 bash 工具與 hook 子程序環境變數洩漏，移除敏感變數並設定 session 目錄權限 700
**開立：** task_pr.py 2026-12-13 14:34:08（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SEC-ommd-env
**分支:** SEC-ommd-env-swe-20261289
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SEC-ommd-env-swe-20261289/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SEC-ommd-env-swe-20261289.md

**git log --oneline main..HEAD:**
12768846 SEC-ommd-env: 修正 bash 工具與 hook 子程序環境變數洩漏，移除敏感變數並設定 session 目錄權限 700

**改了哪些檔與原因:**
- crates/oh-my-moda-config/src/env.rs：新增 SENSITIVE_ENV_VARS（OMMD_AUTH_TOKEN/ANTHROPIC_AUTH_TOKEN/OMMD_API_KEY/ANTHROPIC_API_KEY/OMMD_REMOTE_KEY/OMMD_REMOTE_KEYS 及 OMD_* 舊名）與 ensure_dir_700()（0o700，僅 Unix 設權限）
- crates/oh-my-moda-agent/src/tool/bash.rs：bash 工具 sh -c 子行程 spawn 前 env_remove 所有敏感變數，避免經 SHELL=/bin/bash 外洩 API 金鑰
- crates/oh-my-moda-hooks/src/hook.rs：hook 子行程 spawn 前同樣 env_remove 所有敏感變數
- crates/oh-my-moda-cli/src/session.rs：session 目錄建立（set_pr/load_existing/load_or_create）改用 ensure_dir_700（0o700）
- crates/oh-my-moda-agent/src/cli_session_store.rs：同，agent 端 SessionStore 亦改為 0o700

設計說明：未在主程序環境移除 OMMD_AUTH_TOKEN，因為 anthropic.rs 每次模型請求會直接讀取該變數，移除會壞掉 ommd 自身認證；修正點落在子行程（bash 工具、hook）不繼承敏感變數，符合「對標 Claude Code」與不改對外 CLI 行為的原則。

**驗收條件:**
- 程式碼已修改並 commit（訊息含 Task ID SEC-ommd-env，SHA 12768846）
- 未在本機編譯（build/test 由 GitHub Actions 判定）
- 不合併、不寫測試報告/QA、不移除 worktree
- 程式碼、測試、log 不含金鑰，未讀取/印出/傳遞 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*
