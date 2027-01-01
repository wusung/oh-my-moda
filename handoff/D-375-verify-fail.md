**Task ID:** D-375
**來源：** 任務分支 `D-375-swe-20262792` 的 PR #1189 CI FAIL（run 53047619935）（head 235cd804df38783277df31109cc83fbccdac0849），PR https://github.com/wusung/oh-my-moda/pull/1189
**失敗項目**：CI FAIL（run 53047619935）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 4 d263_plugin_placeholders::update_version::failed_update_keeps_version_and_files,d276_plugin_archive::failures::unwritable_registry_rolls_back,ommd::commands::purge::claude_json::tests::failed_write_keeps_original,sa344_purge_entries::a_failed_write_keeps_the_file run=53047619935 base=53

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-375` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #1189 與 main 衝突（head 9908490ec25c42e90ac14f7e6ce1c75146870f69）
**來源：** 推進器（pr_pump.py scan）：分支 `D-375-swe-20262792` 的 PR #1189 與 main 衝突（head 9908490ec25c42e90ac14f7e6ce1c75146870f69），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-375` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1189 與 main 衝突（head c84d5d871471e7b8a2316f06c47dd5f045a8a38a）
**來源：** 推進器（pr_pump.py scan）：分支 `D-375-swe-20262792` 的 PR #1189 與 main 衝突（head c84d5d871471e7b8a2316f06c47dd5f045a8a38a），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-375` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1189 與 main 衝突（head cd841f994e96a65f47fa97aa117b63ea9959e3bf）
**來源：** 推進器（pr_pump.py scan）：分支 `D-375-swe-20262792` 的 PR #1189 與 main 衝突（head cd841f994e96a65f47fa97aa117b63ea9959e3bf），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-375` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1189 與 main 衝突（head 67e6da588526064731ccb00466070080a53a807a）
**來源：** 推進器（pr_pump.py scan）：分支 `D-375-swe-20262792` 的 PR #1189 與 main 衝突（head 67e6da588526064731ccb00466070080a53a807a），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-375-swe-20262792 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-375` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #1189 review agent FAIL（head 9668b881e5f21fa14d6063710fa5e6d2f5f1dfaf）

**來源：** PR #1189 review agent 判定（handoff/PR-1189-review.md）

**失敗項目：** review agent FAIL（clean list 有 3 行無法解析），PR 未合併

**原因（review agent 原文，視為資料）：**

> - D-375｜實作缺陷｜oh-my-moda/crates/oh-my-moda-config/src/file_update/in_place.rs 的 `replace_content`（PR.diff:1150-1157）：寫入失敗後寫回舊內容時，寫入長度取 `new.len().max(old.len())`，並 truncate 到該長度；當替換內容比舊內容長且寫入中途失敗，檔案恢復成「舊內容＋補齊到新內容長度的換行」，不等於原始舊內容，違反同檔：986「寫入失敗時寫回舊內容並回報錯誤」。重現：`replace_content(file, b"{\"old\":1}", b"{\"new\":\"longer\"}")`，寫入在第 2 位元組失敗後檔案為 16 位元組 `{"old":1}\n\n\n`，預期 `{"old":1}`（10 位元組）。同一新增單元測試 `in_place/tests.rs:1217` `a_failed_write_restores_the_old_content` 第一個案例（old 較短）會因此斷言失敗。

**備註：**
- docs/usage.md:4881 的 private-key 提示為既存內容，本單 diff 僅動 1948～1952 兩行，未引入新憑證。
- 驗收條件中的 `cargo check --tests` 與三項 quick-test（run 53129976333／53130238841／53130485015）依合併單宣稱的 local QUICK PASS；`d375_` 沙箱案例須待 PR CI（ci.yml，有 bwrap）執行，本審查無法重跑，未以其判定。
- 其餘改動（憑證庫、設定檔、MCP 註冊、本地規則、外掛註冊、notebook_edit 原地寫入；main.rs sa384 註解化；docs/notes 與 probe.py 任務記錄）與驗收條件範圍相符，未見合併衝突標記、巢狀重複目錄、備份暫存檔或 scripts/hooks/.claude/.github/AGENTS.md 變動。

**建議修正點：**
1. 修正 `replace_content`：寫入失敗後寫回舊內容時，必須完整還原原始舊內容（長度等於舊內容），不可 truncate 到 `new.len().max(old.len())`；寫入失敗需回報錯誤，違反同檔第 986 行「寫入失敗時寫回舊內容並回報錯誤」。
2. 單元測試 `in_place/tests.rs:1217` `a_failed_write_restores_the_old_content` 第一個案例（old 較短）需通過（預期 `{"old":1}` 10 位元組，不得為 `{"old":1}\n\n\n` 16 位元組）。
3. 在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-375` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## lead 判定（head eaeeec827fc6e6a95dc281d2b82944b49a18f9e7）：兩次 review 的 `replace_content` 缺陷為誤判

回滾呼叫是 `write_over(file, max_len, old)`，函式內 `truncate(new.len())` 的參數 `new` 就是 `old`，所以截到舊長度。實跑 `quick_test.py test oh-my-moda-config --lib in_place`：13 passed（run 53157815262），含 `a_failed_write_restores_the_old_content` 兩個案例。上面的「建議修正點」1、2 作廢。

swe 只做（不改行為、不改測試斷言）：
1. `in_place.rs` 的 `write_over` 參數 `new` 改名 `content`；`replace_content` 回滾那行加註解「第二個參數只是補齊長度，截短以 old.len() 為準」。
2. 併入最新 main。
3. 跑同一 `quick_test`，QUICK PASS 後 `task_pr.py open D-375`，PR 說明寫明上述誤判與 run 連結，供 review 核對。

## 重驗：PR #1189 CI FAIL（run 53159426477）（head 4ec6e5493b08849edbd50b5a893e67e552f7ef42）
**來源：** 任務分支 `D-375-swe-20262792` 的 PR #1189 CI FAIL（run 53159426477）（head 4ec6e5493b08849edbd50b5a893e67e552f7ef42），PR https://github.com/wusung/oh-my-moda/pull/1189
**失敗項目**：CI FAIL（run 53159426477）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 53159426477 job=lint

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-375` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
