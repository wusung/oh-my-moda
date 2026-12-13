**Task ID:** SEC-ommd-env
**PR:** #101 https://github.com/wusung/oh-my-moda/pull/101
**分支：** SEC-ommd-env-swe-20261289
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SEC-ommd-env-swe-20261289
**Head：** 530a2759e06cfcefed9bd7d83304e5b30b2d9c20
**標題：** 修正 bash 工具與 hook 子行程環境變數洩漏，移除敏感變數並設定 session 目錄權限 700
**開立：** task_pr.py 2026-12-13 22:51:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SEC-ommd-env
**分支:** SEC-ommd-env-swe-20261289
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SEC-ommd-env-swe-20261289/oh-my-moda
**交接單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SEC-ommd-env-swe-20261289.md

**git log --oneline main..HEAD:**
530a2759 SEC-ommd-env: 修正 hook 子行程 Command chain 暫時值被提前釋放導致 E0716 編譯失敗
4ba953c5 SEC-ommd-env: 補充 ensure_dir_700 權限行為文件說明（非 Unix 僅建立目錄）
12768846 SEC-ommd-env: 修正 bash 工具與 hook 子行程環境變數洩漏，移除敏感變數並設定 session 目錄權限 700

**改了哪些檔與原因:**
- crates/oh-my-moda-config/src/env.rs：新增 SENSITIVE_ENV_VARS（OMMD_AUTH_TOKEN/ANTHROPIC_AUTH_TOKEN/OMMD_API_KEY/ANTHROPIC_API_KEY/OMMD_REMOTE_KEY/OMMD_REMOTE_KEYS 及 OMD_* 舊名）與 ensure_dir_700()（0o700，僅 Unix 設權限）
- crates/oh-my-moda-agent/src/tool/bash.rs：bash 工具 sh -c 子行程 spawn 前 env_remove 所有敏感變數，避免經 SHELL=/bin/bash 外洩 API 金鑰
- crates/oh-my-moda-hooks/src/hook.rs：hook 子行程 spawn 前同樣 env_remove 所有敏感變數；本次修正 run_hook_command 將 let mut cmd 綁到 Command::new("sh") 而非 chain 結果，避免 E0716 暫時值被提前釋放導致 cargo build/cargo clippy 失敗
- oh-my-moda/crates/oh-my-moda-cli/src/session.rs：session 目錄建立（set_pr/load_existing/load_or_create）改用 ensure_dir_700（0o700）
- crates/oh-my-moda-agent/src/cli_session_store.rs：同，agent 端 SessionStore 亦改為 0o700

**本次修正與原因:**
CI PR #101 兩輪（run 49077306434、49117946580）皆回報 cargo build 失敗（分類：實作缺陷）。實際錯誤為 crates/oh-my-moda-hooks/src/hook.rs:283 E0716 temporary value dropped while borrowed：原本 `let mut cmd = Command::new("sh").arg(...)...kill_on_drop(true)` 綁的是 chain 回傳的 &mut Command 借用，語句結束時暫時值即被釋放，後續 `cmd.env_remove(var)` 使用懸垂參考。修正為 `let mut cmd = Command::new("sh");` 直接持有擁有權，再以陳述式鏈呼叫 mutate，與 crates/oh-my-moda-agent/src/tool/bash.rs 已正確做法一致。本地 cargo 閘門擋 build／check／test，由 GitHub Actions 判定。

**驗收條件:**
- 程式碼已修改並 commit（訊息含 Task ID SEC-ommd-env，HEAD 530a2759）
- 未在本機編譯（build/test 由 GitHub Actions 判定）
- 不合併、不寫測試報告/QA、不移除 worktree
- 程式碼、測試、log 不含金鑰，未讀取／印出／傳遞 ~/.config/litellm-moda/master_key、~/.config/claude-oauth/*、~/.config/nvidia/*

**已合入：** PR #101 08113c722fe1502a6e98f66db0998a9bb9a75dd8（pr_merge.py）
