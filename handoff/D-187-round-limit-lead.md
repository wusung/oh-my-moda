**Task ID:** D-187
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #804 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 804 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

## 退回第 4 次（head 2628fc9c24a2415bc70ed6d495ba3c9a2560e2be）
**來源：** 推進器：分支 `D-187-swe-20262397` 的 PR #804 第 4 次退回：與 main 衝突
**先前退回的 head：** 723db3470fc2、7ebda6a2e829、d730edd8ceaf（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head e1ea711e0ed461482374f0633d6cf4b46877579e）
**來源：** 推進器：分支 `D-187-swe-20262397` 的 PR #804 第 5 次退回：review agent FAIL
**先前退回的 head：** 2628fc9c24a2、723db3470fc2、7ebda6a2e829、d730edd8ceaf（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head ddb51dfbe714be96ecd0184ca29840f65471885b）
**來源：** 推進器：分支 `D-187-swe-20262397` 的 PR #804 第 6 次退回：CI FAIL（run 51681551767）
**先前退回的 head：** 2628fc9c24a2、723db3470fc2、7ebda6a2e829、d730edd8ceaf、e1ea711e0ed4（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 7 次（head d556a9766771c3cae424c14e262a2d92219ff797）
**來源：** 推進器：分支 `D-187-swe-20262397` 的 PR #804 第 7 次退回：review agent FAIL
**先前退回的 head：** 2628fc9c24a2、723db3470fc2、7ebda6a2e829、d730edd8ceaf、ddb51dfbe714、e1ea711e0ed4（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** d556a9766771c3cae424c14e262a2d92219ff797 續做|作廢|排除 <理由>`；只對 head d556a9766771 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

**裁決：** d556a9766771c3cae424c14e262a2d92219ff797 作廢 PR #804 不續做。理由：(1) 分支落後 main 17 commits 且 UNSTABLE；(2) review FAIL 的 EnterWorktreeTool `set_current_dir` 登記問題與 D-284（PR #813，`enter_worktree_tool.rs:76` 同一處）重疊，須等 #813 合入後以新 main 重做；(3) CI 新失敗 `sa050_05_settings_env_does_not_enable_restricted` 與 SA-172 本機唯一失敗為同一測試，需先釐清是否為既有不穩或環境因素。已以 `pr_close.py 804` 關閉（PR-CLOSE OK）。後續：D-187 待 #813 合入後，從最新 main 開新分支重派（沿用登記設計，不沿用 d556a9766 分支）；#785（D-256）的暫緩條件改為 #783 與新 D-187 PR 合入後解除。

### 續做裁決（lead，2026-12-25，回應推進器「merge D-187」停工提醒）
- **選項：續做，但在新分支。** 不在 `D-187-swe-20262397`（d556a9766，已作廢）上續做，也不撤下；D-187 的登記設計仍有效。
- **派工單：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-187-redo-lead.md`，已寫好，**尚未派出**。
- **前置：** PR #813（D-284）合入 main。#813 目前仍 OPEN，所以本單現在不派，也不開 worktree。
- **派出條件：** #813 合入 main 且 swe 名額有空位。兩者成立時，lead 取號派出；取號前不建分支。
- **撤下否決：** 登記問題仍是 v0.11.0 以外的功能缺口，撤下會讓 #785（D-256）的暫緩條件永遠不成立。
- **Done：** 續做裁決完成（新分支，待 #813 合入後派出）。

**狀態確認（lead，2026-12-25）：** PR #813（D-284）仍 OPEN，D-187 派工被其阻擋，lead 無可推進動作。#813 合入後依 `D-187-redo-lead.md` 派出。**Done：** 等待前置 PR，裁決不變。

**稽核註記（lead，2026-12-25）：** 「task PR #804 沒有 OPEN PR」是 #804 已作廢（PR-CLOSE OK）的正常結果，不是待處理項。續做裁決（新分支）已定，撤下不做。派工待 #813 合入。

## 退回第 4 次（head 5496480fe7b49bddf6699efc00f4bca77154295d）
**來源：** 推進器：分支 `D-187-swe-20262441` 的 PR #834 第 4 次退回：與 main 衝突
**先前退回的 head：** 29bedf64ae00、3652bedb614c、4dd141cb8f1d（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-187-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。
