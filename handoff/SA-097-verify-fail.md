**Task ID:** SA-097
**來源：** 推進器（pr_pump.py scan）：分支 `SA-097-swe-20261606` 的 PR #276 與 main 衝突（head 93878daa7fa8d8b95a2d9fc812d2cc2267f02a71），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-097-swe-20261606 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-097-swe-20261606 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-097-swe-20261606 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-097` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## 重驗：PR #314 review agent FAIL（head f0dbacc0eb6d5381b3638387c2612ed5738cf426）
**來源：** 任務分支 `SA-097-swe-20261688` 的 PR #314 review agent FAIL（head f0dbacc0eb6d5381b3638387c2612ed5738cf426），PR https://github.com/wusung/oh-my-moda/pull/314
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-097｜實作缺陷｜VISUAL 模式多行貼上（register 含換行）在 PR.diff:570～584 提前 `return`，跳過 PR.diff:627～629 的 `mode = Normal`、`anchor = None`、`clamp_cursor()` 重置；貼上後殘留 VISUAL 模式與錨點，後續按鍵會誤入 `handle_visual_key` 分支，造成編輯器狀態不一致。
> SA-097｜需求待釐清｜NORMAL 模式的 `d`/`r`/`y`/`c` 均回傳 `Action::None`，依賴上層緩衝動作鍵（PR.diff:340～343），而 AC-077-02 要求 `dw`/`dd`/`ci"`/`viw`+`y` 行為、AC-077-05 涉及 VISUAL 行操作；本 diff 僅含純 domain 引擎，未包含上層 CLI／設定層，無法單独完成驗收條件，需釐清上層是否已提供，否則 AC 無法通過。

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-097` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-18 15:33:00 PM —— dev 要做：(1) 在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-097-swe-20261606 執行 `git merge main` 解決 PR #276 與 main 的衝突（不 rebase／force），僅修本任務的實作缺陷（VISUAL 模式多行貼上 register 含換行在 PR.diff:570～584 提前 return，跳過 PR.diff:627～629 的 mode=Normal、anchor=None、clamp_cursor() 重置）；(2) 本機跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 全綠後 commit；(3) 以 task_pr.py open SA-097 重推 PR（同一張 PR 更新，review 重審新 head）。dev 不做：不跨任務修改非 SA-097 的 handler 檔案，不自行 gh pr merge/close。REQ：docs/requirements/sa/REQ-077-vim-mode.md（commit 151ebfafb，branch sa-097-req077-scope；已新增「範圍釐清」章節：AC-077-02／AC-077-05 需上層 CLI/設定層整合，上層整合為獨立相依任務由 lead 排程，domain 引擎層可獨立驗收）。
