**Task ID:** SA-102
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #281 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 281 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

**Done：** PR #281（SA-102-swe-20261621）已以 pr_close.py 關閉（作廢），分支已作廢並從最新 main 重開。PR 紀錄已移至 handoff/archive/SA-102-merge-platform.md，backlog SA-102 已註記裁決。本單結案。
裁決完成：2026-12-18

## 退回第 4 次（head 0ee591930e7a1c49174c0bf49e18a3cec38819d7）
**來源：** 推進器：分支 `SA-102-swe-20261621` 的 PR #281 第 4 次退回：CI FAIL（run 50076241689）
**先前退回的 head：** 34258d01cbbf、f0dd4732abf4、f6949fc4ae2c（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head 7fffe41660409ab296b6162a74db85e00b916ef4）
**來源：** 推進器：分支 `SA-102-swe-20261621` 的 PR #281 第 5 次退回：review agent FAIL
**先前退回的 head：** 0ee591930e7a、34258d01cbbf、f0dd4732abf4、f6949fc4ae2c（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head 731e5ba216aeead269c2a6c4b8030e68032e4398）
**來源：** 推進器：分支 `SA-102-swe-20261621` 的 PR #281 第 6 次退回：CI FAIL（run 50088452692）
**先前退回的 head：** 0ee591930e7a、34258d01cbbf、7fffe4166040、f0dd4732abf4、f6949fc4ae2c（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 7 次（head 67b189c830b06a07dfd990f6789598adf87f45df）
**來源：** 推進器：分支 `SA-102-swe-20261621` 的 PR #281 第 7 次退回：與 main 衝突
**先前退回的 head：** 0ee591930e7a、34258d01cbbf、731e5ba216ae、7fffe4166040、f0dd4732abf4、f6949fc4ae2c（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-102-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** 67b189c830b06a07dfd990f6789598adf87f45df 續做|作廢|排除 <理由>`；只對 head 67b189c830b0 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

**裁決：** 67b189c830b06a07dfd990f6789598adf87f45df 作廢，從最新 main 重開分支
理由：分支與 main 反覆衝突（args.rs、commands/mod.rs 等多檔衝突），經過 7 輪退回仍未合入，符合 lead 文件「分支一再與 main 衝突時優先作廢並從最新 main 重開分支」。本地驗證通過的程式碼可重新套用於新分支。PR #281 以 pr_close.py 關閉。
裁決完成：2026-12-18

**lead 追記（2026-12-20 04:05，PM 驗收 FAIL 後）：** 本單輪數上限對象 PR #281 已於 12-18 作廢關閉；重開分支 SA-102-swe-20261717 以 PR #328 合入 main。檔尾無新的停下段，本單無待裁決 head，不另裁決。新一輪 Redo（docs/acceptance/SA-102.md：`ommd install` panic「Cannot start a runtime from within a runtime」）是新 PR，不計入 #281 輪數，由推進器 Redo 專用 dev（swe-redo-start.sh）從 main 開。
技術指引（lead 實測 main）：`crates/oh-my-moda-cli/src/commands/install.rs:85` `pub(crate) fn run` 同步函式在 :94 `tokio::runtime::Runtime::new()`，:102／:110 `block_on(fetch_release／apply_install)`；呼叫端 `commands/dispatch.rs:76` 已在 async runtime 內 → 巢狀 runtime panic（exit 101）。修法：`run` 改 `async fn`，改 `.await fetch_release／apply_install`，dispatch.rs:76 改 `.await`；不建新 runtime、不用 block_in_place。回歸測試放 `crates/oh-my-moda-cli/tests/`（以 `#[tokio::test]` 或 assert_cmd 實跑 `ommd install` 子命令，斷言非 101 退出且無 "Cannot start a runtime"），覆蓋 AC-102-01～03。
