**Task ID:** SA-303
**來源：** 推進器（pr_pump.py scan）：分支 `SA-303-swe-20261953` 的 PR #490 與 main 衝突（head 648e89f6984f07e0708a12834a4ecf3d4c8b7f76），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #490 與 main 衝突（head c391cb30d198acdfb6b37053da6412e18c431589）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-303-swe-20261953` 的 PR #490 與 main 衝突（head c391cb30d198acdfb6b37053da6412e18c431589），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #490 與 main 衝突（head ecca006d1fe999cebd71d722279593c5400a729f）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-303-swe-20261953` 的 PR #490 與 main 衝突（head ecca006d1fe999cebd71d722279593c5400a729f），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #490 與 main 衝突（head b942d3c5a11427e4a6836108ad615e8c9298556a）
**來源：** 推進器（pr_pump.py scan）：分支 `SA-303-swe-20261953` 的 PR #490 與 main 衝突（head b942d3c5a11427e4a6836108ad615e8c9298556a），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20261953 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #490 CI FAIL（run 50604721473）（head c1330abecdc58de0334ed25b13d0f1d057bc1527）
**來源：** 任務分支 `SA-303-swe-20261953` 的 PR #490 CI FAIL（run 50604721473）（head c1330abecdc58de0334ed25b13d0f1d057bc1527），PR https://github.com/wusung/oh-my-moda/pull/490
**失敗項目**：CI FAIL（run 50604721473）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50604721473 job=scripts-e2e

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #490 CI FAIL（run 50609654082）（head 7ed34c9480748fe94777906b1fcdeb770f50cc18）
**來源：** 任務分支 `SA-303-swe-20261953` 的 PR #490 CI FAIL（run 50609654082）（head 7ed34c9480748fe94777906b1fcdeb770f50cc18），PR https://github.com/wusung/oh-my-moda/pull/490
**失敗項目**：CI FAIL（run 50609654082）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 50609654082 job=scripts-e2e
> 此 head 的 CI 失敗先前與main 027416557bdf 相同（main 壞了）；main 已修好，但 PR 的 CI 是在壞掉的 main 上跑的：請在分支 git merge origin/main（不 rebase）後重推（pr/*：pr-open.sh；task／fix：task_pr.py open）觸發新 CI，再看是否仍失敗。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #961 CI FAIL（run 52446361841）（head 90bf339c6）
**來源：** lead 判讀 PR #961 的完整 CI（6126 項，3 項失敗），PR https://github.com/wusung/oh-my-moda/pull/961 。沿用分支 `SA-303-swe-20262593`、worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20262593 。
**失敗項目**：

1. `d211_idle_resize::shrinking_and_growing_after_turns`：**產品缺陷，本 PR 造成。** 閒置時把終端縮到放不下底部區，之後打的字不會顯示。根因：`quiet_idle()` 先關閉 ECHO 與 ICANON，`KeyMode::enter()` 才把當時的設定存成 `original`；縮小時 `fall_back()` 開啟回顯，接著 `bar_input.rs::read` 的 `drop(keys)` 又還原成關閉。
2. `req285_ac14_exit::req285_ac14_small_panic`、`req285_ac14_big_then_small_panic`：**測試時序問題，產品正確。** panic 緊接在回合結束之後，訊息把 `● ok` 推出 9 列的畫面，測試來不及看到。

**建議修正點**（lead 已在副本試套用，lint 通過，沒有編譯過；只能執行一次）：

```
python3 -I /tmp/lead-sa303-echo.py /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20262593
git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-303-swe-20262593 diff --stat
```

應印出 `PATCH OK`，只改 `src/interactive/bar_input.rs` 與 `tests/it/req285_ac14_exit.rs`。出現 `AssertionError` 就停下來通知 lead。

接著：`quick_test.py check oh-my-moda-cli` 與 worktree 根目錄的 `python3 -I scripts/py/module_lint.py` 通過 → 筆記追加一節（根因與教訓：改終端設定的先後順序時，要一起檢查「保存並還原」的程式）→ commit（`SA-303:` 開頭）→ 在新 HEAD 用 `quick_test.py test oh-my-moda-cli <名稱>` 依序跑 `d211_`、`d214_`、`d252_`、`req285_`、`sa210_`、`d218_`、`d198_`，一次一組，0 項不算 → 全部通過就用 `task_pr.py open SA-303` 重推。有失敗就停下來通知 lead，不要改斷言讓它通過。

**分類：** 實作缺陷

## 重驗：PR #961 CI FAIL（run 52446361841）（head 90bf339c6ecab4678d003e1e0a4906026a982264）
**來源：** 任務分支 `SA-303-swe-20262593` 的 PR #961 CI FAIL（run 52446361841）（head 90bf339c6ecab4678d003e1e0a4906026a982264），PR https://github.com/wusung/oh-my-moda/pull/961
**失敗項目**：CI FAIL（run 52446361841）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 3 d211_idle_resize::shrinking_and_growing_after_turns,req285_ac14_exit::req285_ac14_big_then_small_panic,req285_ac14_exit::req285_ac14_small_panic run=52446361841 base=52431538203

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-303` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
