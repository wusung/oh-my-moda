**Task ID:** SA-083
**來源：** 任務分支 `SA-083-swe-20261492` 的 PR #209 CI FAIL（run 49767275759）（head c7ab58f7fe53d1a39072205bb770b098e317449d），PR https://github.com/wusung/oh-my-moda/pull/209
**失敗項目**：CI FAIL（run 49767275759）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49767275759 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-083` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #209 review agent FAIL（head 67b986d950fb1576fb1f8f1ff79f738b03c962ed）
**來源：** 任務分支 `SA-083-swe-20261492` 的 PR #209 review agent FAIL（head 67b986d950fb1576fb1f8f1ff79f738b03c962ed），PR https://github.com/wusung/oh-my-moda/pull/209
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-083｜實作缺陷｜install.rs 寫入外掛註冊時的冪等比對欄位不一致:`position(|p| p.name == name)` 比對的是原始 spec（本地路徑安裝時為完整路徑字串，如 `/path/to/plugin`），但 registry entry 儲存的 `name` 是 `display_name`（目錄名，如 `plugin`）。結果同一本地路徑重複執行 `ommd plugin install` 不會更新既有條目，而是重複 push，導致 `plugin list` 出現重複外掛，違反合併單第 17 點宣稱的「冪等」與 AC-063-02。建議將比對改為 `p.name == display_name`，或讓 entry.name 統一使用 `name`。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-083` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #249 review agent FAIL（head d91bc776cc08122bbc32a2269fad6cb971585064）
**來源：** 任務分支 `SA-083-swe-20261557` 的 PR #249 review agent FAIL（head d91bc776cc08122bbc32a2269fad6cb971585064），PR https://github.com/wusung/oh-my-moda/pull/249
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-083｜實作缺陷｜install.rs 以 `display_name` 作為註冊去重鍵（`p.name = display_name`，去重也比對 `display_name`），但 uninstall.rs:14、`enable.rs:13`、`disable.rs:13` 全都用 `p.name == plugin` 直接比對使用者輸入的原始字串。對本地路徑安裝（`ommd plugin install ./foo-plugin`），`display_name` 為目錄名 `foo-plugin`，使用者若以 `./foo-plugin` 執行 uninstall/enable/disable，會找不到條目並報 NOT_FOUND，導致外掛無法被停用／啟用／移除，違反 FR-063-03 與 FR-063-05；與摘要聲稱的「與 enable/disable/uninstall 查詢鍵一致」不符。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-083` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
