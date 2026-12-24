**Task ID:** D-263
**來源：** 任務分支 `D-263-swe-20262380` 的 PR #767 review agent FAIL（head 6046d9e2b72d6d5262e24321ce0e911d40a783da），PR https://github.com/wusung/oh-my-moda/pull/767
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-263｜實作缺陷｜AC-331-14 要求 git 來源有新版本時，`plugin update` 後 `plugin list` 顯示新版本，目前做不到。`update/git.rs` 的 `reinstall` 換版後只改安裝紀錄的 `installed_at`，沒有更新 `version`；`list.rs:15` 印的正是安裝紀錄的 `version`。因此未指定版本安裝的外掛更新後仍顯示 `(v)`，以 `--version` 安裝的仍顯示舊值。`git_source_is_updated` 只檢查 SKILL.md 內容，沒有執行 `plugin list`；Reply 把 L3b（AC-331-14）列為已對應，沒有指出這項差異（派工單規定與條文不同時照條文並在 Reply 指出）。建議:更新成功後從新版 `plugin.json` 讀 `version` 寫入該筆紀錄，並加測「1.0.0 → 1.1.0，更新後 `plugin list` 顯示 1.1.0」；更新失敗時維持原值。若認為版本記錄應留給 SA-083，須先由 lead／sa 修訂 AC-331-14。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-263` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
