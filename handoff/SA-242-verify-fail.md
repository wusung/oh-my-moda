**Task ID:** SA-242
**暫停：** lead 撤回（2026-12-31）：f6b02cfa8 重跑未重現產品缺陷，見 docs/qa/REGRESS-summary-20261231.md；不開修正 swe。
**來源：** 任務分支 `SA-242-swe-20261319` 的 PR #120 CI FAIL（run 49176195658）（head 33fe9c3b483e3a53fe2988d5aaa645f9edce4005），PR https://github.com/wusung/oh-my-moda/pull/120
**失敗項目**：CI FAIL（run 49176195658）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 49176195658 build cargo test 失敗但 log 沒有失敗測試或中止目標（測試編譯失敗？）

**建議修正點**：在原分支修正、commit（不在本機編譯，build／test 由 CI 判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-242` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

---

## 追加：REGRESS-2d50520f7 驗收回歸（部署 2d50520f7）

**失敗項目：** 驗收回歸 PASS→FAIL（baseline regress-676d51c38.md 為 PASS，當 regress-2d50520f7.md 為 FAIL）

**原因（腳本實測）：**
- FAIL 240-5 AC-240-05：指示允許 git 操作使用 bash，但 `git init` 在 -p 未給權限時被 manual mode 擋下，錯誤：「per-call approval required，但未設定權限提示處理器」。PASS 240-1～04（read/grep/glob/write 工具政策）皆正常。

**根因：** PR #1053 (D-336, commit 213a7957e) 在 676d51c38→2d50520f7 間變更了 core_system_prompt.rs 與 tool_usage_policy（刪除待辦自動建議點、新增 P-04/P-18/P-22、重組 sections 接線至 agent.rs），影響了權限提示與工具政策的呈現，導致 SA-242 驗收失敗。

**建議修正點：** 在原分支修正，本機先跑 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 都通過後 commit。只修本任務的問題。

**依據：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-2d50520f7-triage.md`
