**Task ID:** SA-425
**來源：** 任務分支 `SA-425-swe-20263070` 的 PR #1236 review agent FAIL（head c1dba3b707bca5d13c02adbdbd964627bdebf081），PR https://github.com/wusung/oh-my-moda/pull/1236
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-425｜實作缺陷｜`choose()` 的環境變數後援層會錯誤覆蓋「定義 model: inherit」:狀態為「只設 CLAUDE_CODE_SUBAGENT_MODEL=sonnet、代理定義 model: inherit、會話模型為 moda」時，`defined.model.filter(...)` 先把 inherit 剝除，env 層遂回傳 `Choice::Named("sonnet")`，子代理請求 sonnet；預期依 AC-175-19、FR-175-17 與 FR-175-16 第 2 項，定義 inherit 即採用會話模型（moda），不得看第 3 項環境變數。定位:PR.diff `crates/oh-my-moda-agent/src/tool/agent/child_model.rs` 第二個 hunk `choose()`，env 後援層缺少「定義已有 model（含 inherit）則跳過」的守衛；本單 12 項 sa425_ 測試皆未涵蓋「定義 inherit＋環境變數為實際模型」的組合，故不會被現有測試捕到。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-425` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
