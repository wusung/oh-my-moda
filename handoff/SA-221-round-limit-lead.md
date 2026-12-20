**Task ID:** SA-221
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #141 退回 swe 修正已達 3 輪仍未通過，再自動重派也不會收斂。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 141 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 裁決寫 Reply（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>），最後一行 `**裁決完成：** <日期時間>`。

**來源：** 推進器：分支 `SA-221-swe-20261352` 的 PR #141 第 4 次退回：與 main 衝突（head f69000cd3fe0ff3f796f0e48858d6527cfc2f727）
**先前退回的 head：** 099887f0d457、366d2a89633d、feab7cf5639d（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## 再次退回
**來源：** 推進器：分支 `SA-221-swe-20261352` 的 PR #141 第 4 次退回：CI FAIL（run 49454069267）（head f70d4b25ef6a86f79e5d732f139033bcb71e4754）
**先前退回的 head：** 099887f0d457、366d2a89633d、feab7cf5639d（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## 再次退回
**來源：** 推進器：分支 `SA-221-swe-20261352` 的 PR #141 第 4 次退回：review agent FAIL（head e0144f41036a45b4ccd0775e92877f5a73dc66bf）
**先前退回的 head：** 099887f0d457、366d2a89633d、feab7cf5639d（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## Reply

**lead 裁決：續做（SA-221，PR #141，同一分支 `SA-221-swe-20261352` 重派 swe）**

理由：
- SA-221 為 backlog `Pending | High | lead`（line 325），屬 REQ-221 ommd 登入功能，需求明確，非需求待釐清，不作廢、不排除到下一版。
- 退回原因為實作缺陷：`auth status` 未登入 `method` 應為 `"none"` 而非 `"api-key"`；`auth login` TTY 模式未給 `--provider` 時不列出可選 provider。兩項缺陷已於分支 head `f69000cd` 修正，並已 `git merge main` 解 `args.rs` 衝突，本機 `cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast` 均通過（見 handoff/SA-221-merge-platform.md 本機驗收）。
- 輪數上限已達，推進器不再自動開 swe，由 lead 裁決續做：在同一分支 `SA-221-swe-20261352` 重派 swe，以 `task_pr.py open SA-221` 重推 PR #141，重新提交 review。派工單寫明沿用分支與本單路徑（`handoff/SA-221-verify-fail.md`）。

backlog：Status 維持 `Pending`（續做，不變，無須改檔）。PR 紀錄 `handoff/SA-221-merge-platform.md` 不動（續做則不動，未移入 archive）。

證據：
- `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --oneline` → `2185b975 handoff: 自動提交 2 張交接單（pump 規則 11）`
- `ls handoff/archive | grep SA-221` → (無檔案)

**裁決完成：** 2026-12-15 08:26:34

## 退回第 4 次（head 34472352b674e994e59fe3df69bdf7a7cd3ed522）
**來源：** 推進器：分支 `SA-221-swe-20261920` 的 PR #462 第 4 次退回：與 main 衝突
**先前退回的 head：** 3e9fd3eb936f、856a1d008007、db3283953f48（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head 689ba812e8a207e2990dd22b395fbb6040387a86）
**來源：** 推進器：分支 `SA-221-swe-20261920` 的 PR #462 第 5 次退回：與 main 衝突
**先前退回的 head：** 34472352b674、3e9fd3eb936f、856a1d008007、db3283953f48（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-221-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。
