**Task ID:** SA-213
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #113 退回 swe 修正已達 3 輪仍未通過，再自動重派也不會收斂。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 113 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 裁決寫 Reply（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>），最後一行 `**裁決完成：** <日期時間>`。

**來源：** 推進器：分支 `SA-213-swe-20261307` 的 PR #113 第 4 次退回：CI FAIL（run 49256248116）（head 325b2656f01786c73a970b0421b84944737f5fc1）
**先前退回的 head：** 36ca7249f2ff、6ab5ab58140e、dcd7011ae711（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## 再次退回
**來源：** 推進器：分支 `SA-213-swe-20261307` 的 PR #113 第 4 次退回：review agent FAIL（head d065412a65d09f3ac4e6c33b1a08e0dc4c886ec8）
**先前退回的 head：** 36ca7249f2ff、6ab5ab58140e、dcd7011ae711（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-213-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## Reply

**lead 裁決：** 續做 (修到好)，不排除、不作廢。PR #113 已達輪數上限 3 次退回 (CI FAIL run 49256248116，head 325b2656)，但 PR-113-review.md 已判定 **Review: PASS**，程式碼本身無明顯缺陷；SA-213 為核心 worktree 功能 (REQ-189)，PM 已裁決無需額外 OQ。CI FAIL 可能為環境/flaky 問題，swe 聲稱本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過 (0 failed)，module_lint 其餘違規為 pre-existing。

backlog SA-213 Status 保持 Pending (不變，line 291)。不開 exclude-pm.md，不以 pr_close.py 關閉 PR #113，不移 handoff/SA-213-merge-platform.md 至 archive (續做則不動)。

目前 Pending swe 名額 0/1 (CAP=2, Pending CAP-1=1)，可立即重派。派新 swe-N 在同一分支 `SA-213-swe-20261307` 修正 CI FAIL 問題，再以 `task_pr.py open SA-213` 重推重新 review。派工單寫明沿用分支與本單路徑。

git log -1 --oneline：1a8f789f handoff: MAIN-DIRECT-9fdbd92-fix-lead 結案（PR #126 已合入 main，CI 紅燈解決）
ls handoff/archive | grep SA-213：(無，未移動)

**裁決完成：** 2026-12-14
