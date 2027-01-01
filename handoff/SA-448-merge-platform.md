**Task ID:** SA-448
**PR:** #1202 https://github.com/wusung/oh-my-moda/pull/1202
**分支：** SA-448-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-448-swe-20262796
**Head：** 68ece0cd680bd010630fb7276e8655001390793c
**標題：** -p 不存在的斜線命令附 system-reminder（修正 CI NEWFAIL 與 merge-guard FAIL）
**開立：** task_pr.py 2027-01-01 18:14:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-448 任務 PR 重推（修正 CI NEWFAIL 與 merge-guard FAIL）

## 修正內容
1. CI NEWFAIL（5 個測試失敗，現皆通過）：
   - `print_unknown.rs` 將 `near_existing` 比對從 `token`（含前導 `/`）改用 `name`（不含 `/`），避免 `/CODE-REVIEW`、`/USAGE` 等現有命令大小寫變體被誤附提醒。並修正 `registry::COMMANDS` 比對時去掉 `c.name` 的前導 `/`，使大小寫與前綴比對正確生效。
   - `is_user_defined` 檢查不再受 `safe_mode` 影響，使用者定義命令/技能一律不附提醒。
   - 新增大小寫不敏感的使用者命令二次比對（`name_lower`），避免 `/MYCMD` 對應 `/mycmd` 時誤附提醒。
   - `handle()` 新增 `safe_mode` 早期返回：safe_mode 下不載入使用者技能/自訂命令（catalog 為空），無法區分既存在與純不存在命令，故不附 system-reminder，維持原文送模型（與 SA-318 一致）。
   - 將 SA-318 測試中的 `/nosuch a`、`/nosuch hello`、`/pr-comments` 移出「原文送出」清單（SA-448 新行為：附提醒）。
2. merge-guard FAIL（task PR 改了 `handoff/`）：已還原 `handoff/` 與 main 一致，task PR 不再碰 handoff/。
3. PR 與 main 衝突：在 worktree 內執行 `git merge main` 解衝突（不 rebase／force），再 commit 重推。

## 驗收條件
- `cargo check` 通過（本機 QUICK PASS local 68ece0cd68）
- `module_lint` 通過（MODULE-LINT OK）
- `cargo test -p oh-my-moda-cli --test it sa448_`：9 passed；0 failed（GitHub QUICK PASS）
- `cargo test -p oh-my-moda-cli --test it sa318_`：38 passed；0 failed（GitHub QUICK PASS，SA-318 行為保持一致）
- `d138_print_code_review` 相關測試：0 failed（GitHub QUICK PASS）
- 工作目錄乾淨，位於分支 `SA-448-swe-20262796`

## Commits (main..HEAD)
68ece0cd68 SA-448: 還原 handoff/ 與 main 保持一致（task PR 不碰交接單）
1e9507e6a1 SA-448: handoff/ 與 main 保持一致（task PR 不碰交接單）
a6a8fccbd2 SA-448: 合入 main 解決 PR 與 main 衝突（保留 sa448_unknown_slash_command 註冊）
34de47e6c0 SA-448: 補寫 2027-01-01 swe-20262944 修正筆記
f74f606461 SA-448: 修正 near_existing 比對去掉 registry::COMMANDS 前導 /
43d318cf70 SA-448: safe_mode 早期返回並清理註解
6122620243 SA-448: 修正 print_unknown 邊界判斷與 merge-guard handoff 違規
469ab0f133 SA-448: 縮小「與現有命令相近」的判斷範圍，僅檢查 registry::COMMANDS
1b64ab75c6 SA-448: 修正邊界，與現有命令相近的斜線命令不附提醒
931dcc5cd5 SA-448: 補寫交接單 Reply 與驗收結果（cargo check / module_lint / quick_test 均通過）
1b72071915 SA-448: -p 不存在的斜線命令附 system-reminder，原文照送且結束碼 0

TASKPR OPEN
