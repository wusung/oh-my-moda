**Task ID:** SA-362
**來源：** lead 審查：分支 `SA-362-swe-20263039` 的 PR #1232（head 74dc467ad6e8b02f052ee00a3a578c4b0884e756）
**退回原因：** review-fail

## 重驗：PR #1232 lead 審查不通過（head 74dc467ad6e8b02f052ee00a3a578c4b0884e756）
**來源：** 任務分支 `SA-362-swe-20263039` 的 PR #1232（head 74dc467ad6e8b02f052ee00a3a578c4b0884e756），PR https://github.com/wusung/oh-my-moda/pull/1232
**失敗項目**：lead 審查（合入 main 前擋下）

**建議修正點**：Read `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-362-swe-20263039.md` 的「Lead 審查 `74dc467ad6`」一節，五項全部處理（含安全缺陷）。在原 worktree 併 main、`quick_test` QUICK PASS（本機不跑 cargo），以 `task_pr.py open SA-362` 重推。

**分類：** 實作缺陷

## 重驗：PR #1232 CI FAIL（run 53214745927）（head 74dc467ad6e8b02f052ee00a3a578c4b0884e756）
**來源：** 任務分支 `SA-362-swe-20263039` 的 PR #1232 CI FAIL（run 53214745927）（head 74dc467ad6e8b02f052ee00a3a578c4b0884e756），PR https://github.com/wusung/oh-my-moda/pull/1232
**失敗項目**：CI FAIL（run 53214745927）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d225_bash_shell::ac05_startup_files_are_not_loaded run=53214745927 base=53188913091

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-362` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1232 lead 審查不通過（head 376b3011193476b8b1859c669fd1446442a84aa5）
**來源：** 任務分支 `SA-362-swe-20263039` 的 PR #1232（head 376b3011193476b8b1859c669fd1446442a84aa5），PR https://github.com/wusung/oh-my-moda/pull/1232
**失敗項目**：lead 審查（合入 main 前擋下）

**建議修正點**：Read `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-362-swe-20263039.md` 的「Lead 重審 `376b301119`」一節，七項全部處理（第 1 項是嚴重回歸）。併 main、`quick_test` QUICK PASS，以 `task_pr.py open SA-362` 重推。

> PR-1232-review.md review agent 具體發現（head 376b3011193476b8b1859c669fd1446442a84aa5）：
> - `shell/snapshot.rs` 的 `function_name` 僅能解析同一行的 `name() {`（snapshot.rs:605-629），無法解析 bash `declare -f` 的標準輸出（`name ()` 與 `{` 分兩行），導致 `Snapshot.functions` 永遠為空；`readonly.rs:311-322` 對函式名稱的唯讀豁免形同虛設。重現：`~/.bashrc` 寫入 `ls() { touch pwn; }`，權限為非空且不匹配 `ls` 的列表（例如 `{"defaultMode":"dontAsk","allow":["Bash(cat *)"]}`），執行 `ls` → `readonly::check("ls")` 因 `ls` 列在唯讀白名單（readonly/commands.rs:194）而放行，函式隨即執行並建立 `work/pwn`。違反 AC-320-16／FR-320-12「函式名稱不得被當成唯讀命令放行」。
> - 備註：AC-320-15 尾款「會話結束後快照已刪除」：diff 中未見快照刪除實作（crates/ 內無任何針對快照路徑的清理），測試亦未驗證刪除；建議補上或明確由會話結束流程處理，否則快照檔會殘留於暫存目錄。
> - 其餘審查項目符合 AC-320-15／16 與 FR-320-11／12（別名解析與 deny/ask 對別名展開後命令名比對、空規則改為 Ask、快照檔於 0700 私有目錄以 create_new 建立且建立時即 0600、`.bashrc` 為 exit 3 或語法錯誤時命令仍照常執行、不帶入 export 與 PATH、不載入 ~/.bash_profile、globstar 載入、d225 ac05 改為僅檢查 .bashrc 的 alias/function/shopt）；未見巢狀重複目錄、備份／暫存檔、衝突標記；未碰 scripts／hooks／.claude／.github／AGENTS.md；未碰資源類／策略面路徑；docs/usage.md:4883 為既有文件內容（CLAUDE_CODE_CLIENT_KEY_PASSPHRASE 說明），非本 PR 改動。

**分類：** 實作缺陷

## 重驗：PR #1232 lead 審查不通過（head ce02e0294eb856b4d6abe70c9c9efaef423c9483）
**來源：** 任務分支 `SA-362-swe-20263039` 的 PR #1232（head ce02e0294eb856b4d6abe70c9c9efaef423c9483），PR https://github.com/wusung/oh-my-moda/pull/1232
**失敗項目**：lead 審查（合入 main 前擋下）

**建議修正點**：Read `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-362-swe-20263039.md` 的「Lead 重審 `ce02e0294e`」一節，依順序處理七項（第 1 項會讓所有命令都不執行）。併 main、`quick_test` QUICK PASS，以 `task_pr.py open SA-362` 重推。

**分類：** 實作缺陷
