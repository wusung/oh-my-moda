**Task ID:** SA-448
**PR:** #1202 https://github.com/wusung/oh-my-moda/pull/1202
**分支：** SA-448-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-448-swe-20262796
**Head：** 1e9507e6a1c4adda4dc007302d8151d2303ec028
**標題：** -p 不存在的斜線命令附 system-reminder（修正 CI NEWFAIL 與 merge-guard FAIL）
**開立：** task_pr.py 2027-01-01 17:50:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-448 任務 PR 重推（修正 CI NEWFAIL 與 merge-guard FAIL）

## 修正內容
1. CI NEWFAIL（5 個測試失敗，現皆通過）：
   - `print_unknown.rs` 將 `near_existing` 比對從 `token`（含前導 `/`）改用 `name`（不含 `/`），避免 `/CODE-REVIEW`、`/USAGE` 等現有命令大小寫變體被誤附提醒。並修正 `registry::COMMANDS` 比對時去掉 `c.name` 的前導 `/`，使大小寫與前綴比對正確生效。
   - `is_user_defined` 檢查不再受 `safe_mode` 影響，使用者定義命令/技能一律不附提醒。
   - 新增大小寫不敏感的使用者命令二次比對（`name_lower`），避免 `/MYCMD` 對應 `/mycmd` 時誤附提醒。
   - `handle()` 新增 `safe_mode` 早期返回：safe_mode 下不載入使用者技能/自訂命令（catalog 為空），無法區分既存在與純不存在命令，故不附 system-reminder，維持原文送模型（與 SA-318 一致）。
   - 將 SA-318 測試中的 `/nosuch a`、`/nosuch hello`、`/pr-comments` 移出「原文送出」清單（SA-448 新行為：附提醒）。
2. merge-guard FAIL（task PR 曾改 `handoff/`）：已還原 `handoff/` 與 main 一致，task PR 不再碰 handoff/。
3. PR 與 main 衝突：在 worktree 內執行 `git merge main` 解衝突（不 rebase／force），再 commit 重推。

## 驗收條件
- `cargo check` 通過（本機 QUICK PASS local 1e9507e6a）
- `module_lint` 通過
- `cargo test -p oh-my-moda-cli --test it sa448_`：9 passed；0 failed（GitHub QUICK PASS）
- `cargo test -p oh-my-moda-cli --test it sa318_`：38 passed；0 failed（GitHub QUICK PASS，SA-318 行為保持一致）
- `d138_print_code_review` 相關測試：0 failed（GitHub QUICK PASS）
- 工作目錄乾淨，位於分支 `SA-448-swe-20262796`

## Commits (main..HEAD)
<git log --oneline main..HEAD 於重推時填入>

TASKPR OPEN
