**Task ID:** SA-346
**來源：** 任務分支 `SA-346-swe-20262662` 的 PR #1013 CI FAIL（run 52617545487）（head 3d3bbf85a0e65d23e0dc23ab5667ef7b85b32f43），PR https://github.com/wusung/oh-my-moda/pull/1013
**失敗項目**：CI FAIL（run 52617545487）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 req285_ac14_exit::req285_ac14_big_then_small_sigterm run=52617545487 base=52588039204

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-346` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決（取代「建議修正點」）：CI 失敗與本任務無關，不要改碼

- 失敗的 `req285_ac14_big_then_small_sigterm` 是終端縮小時 Enter 可能卡住的既有缺陷，與 hook matcher 無關，另開任務修正。
- 只做一件事：在原 worktree 用 Bash tool 以 `run_in_background=true` 執行 `bash /tmp/lead-346/run3.sh`。它會併入 main、確認本任務的改動與核准版本相同、跑相關測試，全部通過才更新 PR #1013，CI 會隨新 head 重跑。
- 證據：最後一行是 `SA346-R3 DONE`，且有一行 `TASKPR OPEN`。出現 `STOP`、`BAD` 或 `HAS FAILURES` 就貼完整輸出通知 lead，不改程式、不改測試、不重跑。

## 重驗：PR #1058 review agent FAIL（head 7c62af3a0420020b9803bfa01bd78f583247574c）
**來源：** 任務分支 `SA-346-swe-20262717` 的 PR #1058 review agent FAIL（head 7c62af3a0420020b9803bfa01bd78f583247574c），PR https://github.com/wusung/oh-my-moda/pull/1058
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-346｜實作缺陷｜`oh-my-moda/crates/oh-my-moda-hooks/src/hook/permission_request.rs` 的 `judge` 未正確處理 exit code:REQ-309 輸出表規定 exit 2 與任何 decision 應視為「不算決策」，AC-309-09 規定「exit 2；'ALLOW'；… → 未執行」以及「exit 1＋allow＋onFailure block → 未執行」；目前把 0/1/2 統一當合法碼直接採用 `allow`，且 `exit 2 + deny` 也會拒絕。可重現:(1) hook 回 `{"behavior":"allow"}`，exit code 2 → 預期不執行，實際執行；(2) hook 回 allow、exit code 1、`onFailure: "block"` → 預期未執行並回 blocking，實際執行；(3) hook 回 deny、exit code 2 → 預期不算決策（不拒絕），實際拒絕。對應 guard 行:`Some(Decision::Allow { .. }
> SA-346｜需求待釐清｜新增測試 `sa346_permission_request_8b` 期許 exit 2 + allow 執行，與 AC-309-09「未執行」矛盾；測試與驗收條件不一致，需以 AC 為準修正測試與實作。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-346` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-31 PM —— dev 要做：修正 `crates/oh-my-moda-hooks/src/hook/permission_request.rs` 的 `judge`，使 exit 2 與任何 decision 視為「不算決策」（符合 AC-309-09「未執行」）；修正測試 `sa346_permission_request_8b`，期許 exit 2 + allow 不執行，與 AC-309-09 一致。dev 不做：不改 AC-309-09；不動與批次 3 PermissionRequest 無關的其他事件。REQ：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-309-hook-events.md（AC-309-09），若有修訂附 commit。

### lead 裁決：以本節為準，取代「釐清完成」與「建議修正點」（2026-12-31）

1. `allow`＋exit 2 **要執行**，不改成「不算決策」。REQ-309「`PermissionRequest` 的決策」表第一列是 Claude Code 實測結果：「`behavior: "allow"`；同上加 exit 1 或 exit 2 → 執行」。AC-309-09 的「exit 2 → 未執行」是指 hook 只有結束碼 2、沒有輸出決策。`deny`＋exit 2 同樣要拒絕。`sa346_permission_request_8b` 的期望不變。
2. 審查指出的 `allow`＋exit 1＋`onFailure: "block"` 是真的缺陷：應拒絕，目前會執行。
3. 另有 lead 查到的缺陷：hook 以內部工具名稱 `bash` 比對 matcher，`Bash` 永遠不符合，所以 17 項測試失敗；`module_lint` 沒過；取消詢問的 token 沒有傳進執行緒；hook 的 `allow` 沒有先經過 `may_approve`。

**lead 正在做修正檔。完成前不要改檔、不要 commit、不要重推。** 完成後會在本單追加「修正檔已備好」並通知。

### lead：修正檔已備好（取代以上所有步驟）

照 `/tmp/lead-346e/step.md` 執行。根因：hook 比對時沒把工具名稱換成 Claude Code 的名稱。測試通過後停下等審查，不重推。

### lead 審查：可以重推 PR #1058

用 Bash 工具（`run_in_background: true`）執行 `bash /tmp/lead-346f/open_pr.sh > /tmp/lead-346f/open.log 2>&1`，完成後貼 `tail -20 /tmp/lead-346f/open.log`，最後要有 `TASKPR OPEN`。執行前不要再 commit，不要自己寫 PR 說明。出現「停止」或錯誤時貼輸出後停下。

## 重驗：PR #1058 CI FAIL（run 52881110759）（head 485f5ec3d94c811d140a018c7837adf5db509819）
**來源：** 任務分支 `SA-346-swe-20262717` 的 PR #1058 CI FAIL（run 52881110759）（head 485f5ec3d94c811d140a018c7837adf5db509819），PR https://github.com/wusung/oh-my-moda/pull/1058
**失敗項目**：CI FAIL（run 52881110759）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 52881110759 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-346` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決：不是本任務的問題，暫停重做

PR #1058 這次 CI 失敗（run 52881110759）是 main 的測試編譯失敗（`compact_carry/tests.rs` 缺 `agent_provider`），與 SA-346 無關。修正單：/home/ubuntu/Workspace/oh-my-moda/handoff/MAIN-CI-fail-39782aaff0a6-swe-20262722.md 。


**main 已修好（PR #1063 合入，lead 2026-12-31）：** 上次 CI 失敗只因 main 編譯不過，本任務的程式不用改。接手的 swe 只做一件事：在 worktree 工作區乾淨時執行 `bash /tmp/lead-346f/open_pr.sh`（它會併入 main、檢查並以 lead 的說明重推）。不要先寫筆記、不要自己寫 PR 說明。最後一行是 `TASKPR OPEN` 就結束；失敗就貼最後 30 行並通知 lead。

## 重驗：PR #1058 CI FAIL（run 52889441127）（head 32cbe8c0ae5e5edc35963538c8c9a291c2d5a8a2）

**失敗項目**：5 項子代理測試以 stack overflow 中止（`d292_` 2 項、`d293_` 1 項、`subagent_tool_exec_test` 2 項）。
**分類：** 實作缺陷

### lead：修正檔已備好（取代以上所有步驟與自動交接單的 Steps）

根因：權限詢問的 future 內嵌在每次工具呼叫裡，子代理每多一層就多占一份堆疊。修正檔把它放到堆上，筆記也在修正檔內。

只做一件事：用 Bash 以 `run_in_background: true` 執行 `bash /tmp/lead-346g/run.sh > /tmp/lead-346g/run.log 2>&1`。它會併入 main、套修正檔、commit、檢查、跑 4 組測試，全過後以備好的說明重推 PR #1058。執行前工作區必須乾淨：不要先寫筆記、不要改檔、不要自己 commit、不要自己執行 `task_pr.py`。

- 最後一行是 `TASKPR OPEN`：貼 `tail -12 /tmp/lead-346g/run.log`，結束。
- 出現 `STOP` 或 `SA346 HAS FAILURES`：貼最後 30 行，通知 lead，停下。

## 重驗：PR #1058 CI FAIL（run 52894166193）（head 3839ab8c1107ec27bf69a2ccb479ae530aac7f60）
**來源：** 任務分支 `SA-346-swe-20262717` 的 PR #1058 CI FAIL（run 52894166193）（head 3839ab8c1107ec27bf69a2ccb479ae530aac7f60），PR https://github.com/wusung/oh-my-moda/pull/1058
**失敗項目**：CI FAIL（run 52894166193）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d144_readonly_bash::read_rules_restrict_commands_under_any_name run=52894166193 base=52866116178

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-346` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
