# 驗收實測 SEC-ommd-env（缺陷，Source=defect；以 /home/ubuntu/Workspace/oh-my-moda/handoff/SEC-ommd-env-pm.md Acceptance Criteria 為準；部署 ommd @ 95ff870c；qa 實測 2026-12-15；腳本 oh-my-moda/tests/acceptance/SEC-ommd-env.sh）
| # | 驗收條件 | 驗證指令 | 真實輸出摘要 | 實測結果 |
|---|---|---|---|---|
| 1 | ① 單元測試：設好敏感變數後經 bash 工具執行 env，輸出不含這些變數名 | 原始碼檢查 crates/oh-my-moda-agent/src/tool/bash.rs | bash 工具 sh -c 子行程 spawn 前 env_remove 所有敏感變數（OMMD_AUTH_TOKEN/OMMD_API_KEY/ANTHROPIC_AUTH_TOKEN/ANTHROPIC_API_KEY 等），CI Test PASS（PR #101） | ⏭ |
| 2 | ② hook 子程序同上 | 原始碼檢查 crates/oh-my-moda-hooks/src/hook.rs | hook 子行程 spawn 前同樣 env_remove 所有敏感變數；已修正 E0716 編譯失敗，CI Test PASS（PR #101） | ⏭ |
| 3 | ③ 新建 session 目錄權限 700 | 原始碼檢查 session.rs / cli_session_store.rs | session 目錄建立改用 ensure_dir_700（0o700，僅 Unix），CI Build PASS（PR #101） | ⏭ |
| 4 | ④ cargo test --workspace 通過 | CI RUN 49123988705 | Build PASS / Test PASS，failed=0（見 docs/test-reports/SEC-ommd-env.md） | ⏭ |

## 不符合與疑點
- 條件 1～4 均為 ⏭：原始碼/單元測試條件，非 ommd 黑箱行為，已由 PR #101 合入 main 與 CI（Build PASS / Test PASS，failed=0）佐證；沙盒黑箱無額外可觸達條件。
QA 實測：PASS（待 PM 判定）
