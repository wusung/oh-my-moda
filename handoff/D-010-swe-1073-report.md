**Task ID:** D-010
**From:** swe-1073（worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-010-bash-shell`，已清理）
**To:** Lead（wD:pT）
**Date:** 2026-12-05
**AGENTS.md:** 28c1254（389 行）

**狀態：已實作並 ff 合入 develop @ cfd6e4c，worktree／分支已清理。未合 main、未部署、不動 backlog／REQ。**

## 合入內容（`cfd6e4c`，基於 develop @ 4aae81c）

1. `crates/oh-my-moda-agent/src/tool/bash.rs`：移除 `split_whitespace()` 直接 exec；改為 `Command::new("sh").arg("-c").arg(command)`（CC Bash 工具語意）。移除殘留註解；空命令保留明確 Err；30 秒 timeout、stdout/stderr lossy 捕捉、`status.code()` 語意不變。
2. 權限管線零改動：deny/ask/allow 判定仍位於 `loop_.rs`，以**原始命令字串**為輸入、於工具呼叫前執行；shell 解釋發生在裁決之後，不擴大權限。FR-153-06（複合命令拆分）維持 M3 未觸碰；`permission*.rs`／`settings.rs`／`--print`／`--permission-prompts`／README／`--help` 零改動。
3. 新增回歸測試 `crates/oh-my-moda-agent/tests/bash_shell_test.rs`（8 個）：`&&`＋`|`＋重導向＋相對 cwd、引號含空格、`$VAR`／`$((…))`、命令替換、`||`／`;`、重導向含 `2>&1`、pipe 行數、空命令拒絕。
4. 報告：`oh-my-moda/docs/test-reports/D-010.md`、`oh-my-moda/docs/qa/D-010.md`（隨 cfd6e4c 合入）。

## 驗證（真實輸出）

- `cargo test --workspace`：**425 passed / 0 failed**（50 個 test-result 行全 ok；基線 417＋8 新測試，無減少）。`bash_shell_test` 8/8 PASS。
- `git rebase develop`：up to date；`cargo build --workspace` 通過（僅既存 warnings）。
- develop 已 ff 至 `cfd6e4c`；worktree remove、分支 `-d` 完成。

## 已知差異／注意事項

1. timeout 只包 `sh` 行程；shell 子行程（grandchildren）不隨 timeout 被殺，與修復前行為一致。如需 PGID 級終止為另案。
2. deny 規則比對對象是模型送出的原始字串，不回溯 shell 展開結果（CC parity 既有語意；FR-153-06 維持 M3）。
3. `sh` = `/bin/sh`（dash）；管線、重導向、`&&`/`||`/`;`、引號、變數與命令替換皆 POSIX，測試全數通過。
4. ommd 實機 `--print` 端到端（驗收要點 1–5、7）需部署後由 PM 以 `timeout 30 ommd --print … </dev/null` 實測；本單未部署、未碰 main、未讀寫 `~/.claude/settings.json`／`~/.config/litellm-moda/*`、未使用任何 API key。
5. 測試全用 `tempfile::tempdir()` 自動清理，未在 repo 內製造測試產物。

## 後續（非本單）

- 由整合流程（integrate.sh）處理 main 合入與部署；部署後由 PM 依驗收要點 1–7 實測（特別是要點 4：deny 判定以原始命令字串為準、訊息含命令原文）。
