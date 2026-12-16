**Task ID:** SA-172
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #108 退回 swe 修正已達 3 輪仍未通過，再自動重派也不會收斂。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 108 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 裁決寫 Reply（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>），最後一行 `**裁決完成：** <日期時間>`。

**來源：** 推進器：分支 `SA-172-swe-20261302` 的 PR #108 第 4 次退回：CI FAIL（run 49162855919）（head defbfe03a35788b57fbb0396a275658f9ca6e25f）
**先前退回的 head：** 5fb83094c2ca、8a25af1b6ce0、cd5037475fba（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## 再次退回
**來源：** 推進器：分支 `SA-172-swe-20261302` 的 PR #108 第 4 次退回：review agent FAIL（head 520b0e02341cc346f04d96b8ca628de9b8da908e）
**先前退回的 head：** 5fb83094c2ca、8a25af1b6ce0、cd5037475fba（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## 再次退回
**來源：** 推進器：分支 `SA-172-swe-20261302` 的 PR #108 第 4 次退回：CI FAIL（run 49420478433）（head eb6c4798b5191b6416cd18624257869289c2c697）
**先前退回的 head：** 5fb83094c2ca、8a25af1b6ce0、cd5037475fba（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## 再次退回
**來源：** 推進器：分支 `SA-172-swe-20261302` 的 PR #108 第 4 次退回：CI FAIL（run 49455347573）（head 602719ce94bf294ddba19ae931a676e6d5b93f83）
**先前退回的 head：** 5fb83094c2ca、8a25af1b6ce0、cd5037475fba（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## 再次退回
**來源：** 推進器：分支 `SA-172-swe-20261302` 的 PR #108 第 4 次退回：CI FAIL（run 49711374932）（head fdc84d69e15a1ec4d744c46ab51a83c6e6d195f6）
**先前退回的 head：** 5fb83094c2ca、8a25af1b6ce0、cd5037475fba（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-172-verify-fail.md）
**已達輪數上限 3：** 推進器不再自動開 swe 修正。

## Reply

**lead 裁決：** 續做（修到好），不排除、不作廢。PM 於 2026-12-14 03:39 已釐清 FR-172-09 讀取例外（例外清單限 ~/.claude/ 下 skills/plugins/rules/agents/commands/CLAUDE.md 與 ommd 對應之使用者層自用目錄；write 例外初版不開放，fail-closed），需求不再待釐清。剩餘僅為 block.rs 與 block/tests.rs 的型別實作缺陷（Option<String> 與 Result 用 ? 不成立；json! 與 &json_args 型別混用），具體可修，非需求問題。

backlog Status 保持 Pending（不變）。不開 exclude-pm.md，不以 pr_close.py 關閉 PR #108，不移 handoff/SA-172-merge-platform.md 至 archive（續做則不動）。

因目前 swe 名額已滿（CAP=2，Pending 已達 CAP-1=1，SA-242-swe-20261319 佔用），名額釋放後派新 swe-N 在同一分支 `SA-172-swe-20261302` 修正上述型別缺陷，再以 `task_pr.py open SA-172` 重推重新 review。派工單寫明沿用分支與本單路徑。

git log -1 --oneline：5e82695a handoff: 自動提交 1 張交接單（pump 規則 11）
ls handoff/archive | grep SA-172：（無，未移動）

**進展（2026-12-15）：** swe-20261343 已在分支 SA-172-swe-20261302（不從 main 重建）修正 block.rs/block/tests.rs 型別缺陷；本機 `cargo check --workspace --tests` Finished 無 error、`cargo test --workspace --no-fail-fast` 576 passed 0 failed；以 `task_pr.py open SA-172` 重推同一張 PR #108（head 520b0e02，未另開）。PR #108 狀態：`gh pr view 108` → state=OPEN, headRefName=SA-172-swe-20261302, mergedAt=null，等待 推進器 開 review tab → merge-guard/CI/review → pr-merge.sh 合入 main。CI 為最終判定。
**裁決完成：** 2026-12-15 Lead（續進原裁決「續做」，未變）
