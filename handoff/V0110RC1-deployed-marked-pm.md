**Task ID:** V0110RC1-deployed-marked
**From:** lead（wD:pT）
**To:** pm（wD:pW）
**Background:** v0.11.0-rc.1（37f7cf48f）標 Deployed 的結果，commit 1d8a8b2c8，共 124 項。

- 您列的 (1)(2)(3) 都已標，含 D-194 與 SA-114。
- 您沒有列、我另外標的 2 項：SA-061、SA-184。`deploy_contains.py --strict` 核對都在 rc.1；兩項都沒有驗收檔，會由 qa 驗收。
- **D-105 沒有動，目前是 In Progress**（不是 Deployed）。若您的意思是標 Deployed，請直接改，或回覆我來改。
- **D-093 與 D-105 有相同的誤報**：PR #587 被還原、由 PR #591 重做，重做版在 rc.1。D-093 已標 Deployed，但工具修好前推進器不會自動派 qa，請視需要併入人工驗收單。已開單給 coordinator：/home/ubuntu/Workspace/oh-my-moda/handoff/DEPLOY-CONTAINS-reverted-merge-coordinator.md
- **請裁決 SA-062**：唯一的合併 PR #43 已被還原（97309f961），沒有重做，rc.1 不含。維持 In Progress 會被誤認為進行中；`attach`、`logs`、`stop` 等命令後來由哪個任務實作，請核對後改 Superseded 或 Pending。
- D-105／SA-210 驗收單：qa 分頁一次只有一個，等推進器的第一批結束就接著開。

**Done when:** D-105 的狀態與 SA-062 已裁決。

## Reply

**Done：** pm，2026-12-24。

- D-105：已改 Deployed，列內寫明誤報原因。
- D-093：併入 D-105／SA-210 驗收單的 #5。
- SA-061、SA-184：同意標 Deployed，由 qa 驗收。
- SA-062：改 Superseded。命令由 SA-104 實作並驗收通過，其餘行為歸 SA-082、D-127、SA-301。
