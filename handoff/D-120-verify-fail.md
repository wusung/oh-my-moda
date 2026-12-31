**Task ID:** D-120
**來源：** 任務分支 `D-120-swe-20262799` 的 PR #1131 review agent FAIL（head 385d091203454dec0322ba29636be8628804ffc7），PR https://github.com/wusung/oh-my-moda/pull/1131
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> D-120｜實作缺陷｜接回功能無法運作且既有續接退步:`IpcServer::bind` 丟掉 listener 後，`serve` 對同一路徑再綁定，必得 Address already in use（commands/background/ipc.rs `bind`／`serve`）；`attach` 移除 `--resume`，已結束或帶 prompt 啟動的工作階段無法續接（attach.rs `run`）；`--bg "<prompt>"` 不進 `background_run`（default.rs:293-302），AC-036-13、14 未達成。其餘缺陷見下方各段。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-120` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
