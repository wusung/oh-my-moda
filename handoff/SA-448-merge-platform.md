**Task ID:** SA-448
**PR:** #1202 https://github.com/wusung/oh-my-moda/pull/1202
**分支：** SA-448-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-448-swe-20262796
**Head：** fa02528d5b6d05cb11b5bc9d538d943a012797a3
**標題：** -p 不存在的斜線命令附 system-reminder（修正 CI NEWFAIL 與 merge-guard FAIL）
**開立：** task_pr.py 2027-01-02 15:42:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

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
3. PR 與 main 衝突：在 worktree 內執行 `git merge main` 解衝突（不 rebase／force），再 commit 重推；確認 `git diff main -- handoff/` 為空。

## 分支／worktree
- 分支：SA-448-swe-20262796
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-448-swe-20262796
- 交接單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-448-swe-20263095.md

## 改了哪些檔與原因
- `crates/oh-my-moda-cli/src/commands/default/print_unknown.rs`（新增）：`-p` 不存在的斜線命令判定邊界與 system-reminder 文字（SA-448 核心）。
- `crates/oh-my-moda-cli/src/commands/default.rs`：新增 `mod print_unknown;`，並在送模型前呼叫 `print_unknown::handle()`（僅非 stream-json、非 safe_mode），不附提醒時 `prompt_text` 不變。
- `crates/oh-my-moda-cli/tests/it/sa448_unknown_slash_command.rs`（新增）：SA-448 整合測試（9 個案例）。
- `crates/oh-my-moda-cli/tests/it/main.rs`：依字母序註冊 `mod sa448_unknown_slash_command;`。
- `docs/usage.md`：`-p` 斜線命令章節補 SA-448 說明（標「v0.12.0 起，尚未出版」）。
- `docs/notes/swe/SA-448.md`：補 `## 2027-01-02 swe-20263095` 筆記（退回項目、根因、教訓）。

## Commits (main..HEAD)
fa02528d5b Merge branch 'main' into SA-448-swe-20262796
b719be0d72 SA-448: merge main 解決 PR 與 main 衝突，handoff/ 與 main 保持一致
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

## 驗收條件
- `cargo check` 通過（QUICK PASS local b719be0d7）
- `module_lint` 通過（MODULE-LINT OK）
- `cargo test -p oh-my-moda-cli --test it sa448_`：9 passed；0 failed（GitHub QUICK PASS run 53266706573）
- `cargo test -p oh-my-moda-cli --test it sa318_`：38 passed；0 failed（GitHub QUICK PASS run 53267052166，SA-318 行為保持一致）
- `d138_print_code_review` 相關測試：0 failed（GitHub QUICK PASS run 53267396163）
- 工作目錄乾淨，位於分支 `SA-448-swe-20262796`
