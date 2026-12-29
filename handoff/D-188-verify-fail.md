**Task ID:** D-188
**來源：** 任務分支 `D-188-swe-20262626` 的 PR #987 CI FAIL（run 52557881955）（head 64ba4b42177316d3db7f4fc20a8da45bdba33806），PR https://github.com/wusung/oh-my-moda/pull/987
**失敗項目**：CI FAIL（run 52557881955）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 52557881955 build cargo build 失敗

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-188` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 裁決（2026-12-30）

原因是與 PR #980 併入後的語意衝突。修正步驟寫在 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-188-swe-20262626.md` 最後一節，照該節執行，不要另外修改。
