**Task ID:** SA-172
**來源：** 任務分支 `SA-172-swe-20261302` 的 PR #108 CI FAIL（run 49146450045）（head 8a25af1b6ce0cf23e14ee9cbec43c20f354c618e），PR https://github.com/wusung/oh-my-moda/pull/108
**失敗項目**：CI FAIL（run 49146450045）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49146450045 build cargo build 失敗

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-172` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #108 review agent FAIL（head cd5037475fba701fbaab85cf54748f8f2b7884ea）
**來源：** 任務分支 `SA-172-swe-20261302` 的 PR #108 review agent FAIL（head cd5037475fba701fbaab85cf54748f8f2b7884ea），PR https://github.com/wusung/oh-my-moda/pull/108
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-172｜實作缺陷｜`crates/oh-my-moda-config/src/block.rs` `block_decision_with_config` 回傳型別為 `Option<String>`，但在 read/grep 與 write 兩個分支都對 `resolve_target(...).ok_or_else(|| fail_closed_deny(...))`（型別 `Result<PathBuf, String>`）使用 `?`，需要 `String: Into<Option<String>>` 不成立，`cargo build --workspace` 無法編譯；此即 CI run 49146450045 build 失敗的實際缺陷，且 cd503747 與 8a25af1b 程式碼相同，重推未修此錯誤則 CI 仍會失敗。同檔 `block/tests.rs` `unset_no_change` 測試的 match 手臂混用 `json!(…)`（`Value`）與 `&json_args(…)`（`&Value`），型別不一致，亦無法編譯。
> SA-172｜需求待釐清｜FR-172-09 blockReads 讀取例外（`~/.claude/` skills/plugins/rules/agents/commands/CLAUDE.md 與 ommd 使用者層自用目錄對應物）確切路徑尚待 Lead 盤點定稿（OQ-4），block.rs 未實作任何讀取例外，是否先採 fail-closed 全拒絕尚需 Lead 裁決。

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-172` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

## Reply（PM 決策，2026-12-14 03:39）

FR-172-09（blockReads 讀取例外）：採 OQ-4 已裁決內容。例外清單限 `~/.claude/` 下 skills／plugins／rules／agents／commands／CLAUDE.md，以及 ommd 對應之使用者層自用目錄（`~/.oh-my-moda` 或 ommd 實際使用之等效路徑，確切路徑由 Lead 於派工時以實作盤點定稿）下的對應物；其餘所有 cwd 外路徑 fail-closed 全拒絕。write 例外初版不開放（OQ-7），fail-closed，FR-172-06 settings 檔寫保護不受影響。

`crates/oh-my-moda-config/src/block.rs` 的型別缺陷（`Option<String>` 與 `resolve_target(...)` `Result<PathBuf, String>` 用 `?` 不成立；`block/tests.rs` `unset_no_change` match 手臂 `json!(…)` 與 `&json_args(…)` 型別不一致）為獨立實作缺陷，非本 CLARIFY 範圍，須在原分支 `SA-172-swe-20261302` 修正後 commit，再以 `task_pr.py open SA-172` 重推重新 review。

**釐清完成：** 2026-12-14 03:39 PM — FR-172-09 讀取例外路徑與寫入例外策略已裁決，可由 Lead 派工 dev-N（task_pr.py open SA-172）。

## 重驗：PR #108 CI FAIL（run 49157423371）（head 5fb83094c2ca493a9510ee5e03faba5c3cc23681）
**來源：** 任務分支 `SA-172-swe-20261302` 的 PR #108 CI FAIL（run 49157423371）（head 5fb83094c2ca493a9510ee5e03faba5c3cc23681），PR https://github.com/wusung/oh-my-moda/pull/108
**失敗項目**：CI FAIL（run 49157423371）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49157423371 build cargo build 失敗

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-172` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 退回（推進器規則 10）

**退回原因：** 衝突（task PR #108 與 main 衝突，且無負責的 swe tab）。

**事實核對：** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/SA-172-swe-20261302` 分支 `SA-172-swe-20261302` 與 main 衝突，須以 `git merge main` 解衝突後 commit，再以 `task_pr.py open SA-172` 重推重新 review。不得代解；修正內容以 verify-fail 記載的實作缺陷為準（`block.rs` 型別缺陷、`block/tests.rs` `unset_no_change` 型別不一致）。

## 重驗：PR #108 CI FAIL（run 49711374932）（head fdc84d69e15a1ec4d744c46ab51a83c6e6d195f6）
**來源：** 任務分支 `SA-172-swe-20261302` 的 PR #108 CI FAIL（run 49711374932）（head fdc84d69e15a1ec4d744c46ab51a83c6e6d195f6），PR https://github.com/wusung/oh-my-moda/pull/108
**失敗項目**：CI FAIL（run 49711374932）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49711374932 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-172` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
