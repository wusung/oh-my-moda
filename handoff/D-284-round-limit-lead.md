**Task ID:** D-284
**From:** 推進器（輪數上限）
**To:** lead（wD:pT）
**Background:** PR #813 退回 swe 修正已達 3 輪仍未通過。推進器自動續做到 6 輪（lead 不必回覆即繼續）；之後每 3 輪停下一次，在檔尾追加「## 退回第 N 次（head …）」段，等 lead 對該段 head 裁決；同一 PR 續做最多有效 2 次（2026-12-16）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-verify-fail.md 各段退回原因，判斷卡點（需求不清、分支過舊、模型能力、範圍過大）。
2. 裁決（AGENTS.md：排除或修到好由 lead 依資源與重要性決定）：續做（推進器在同一分支再開 swe，不必另派）、排除到下一版（交 PM 以 release-plan.sh 排除）、拆小或補需求後在**同一分支**重派 swe（派工單寫明沿用分支與本單路徑）、或作廢並以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py 813 --reason "<裁決理由>"` 關閉 PR（lead 自行執行，不交使用者；使用者 2026-12-13）。
3. 依 reference/roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表，同一個 commit 改 backlog Status（延期＝Pending＋Notes、等釐清／等前置＝Blocked、只有需求取消才用作廢）、開後續單（<ID>-exclude-pm.md／<ID>-clarify-pm.md）、PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-merge-platform.md 移到 handoff/archive/（續做則不動）。
4. 推進器只認**檔尾最新停下段之後**、head 與該段相同的 `**裁決：** <head 40 位> 續做|作廢|排除 <理由>` 一行（附 git log -1 --oneline 與 ls handoff/archive | grep <ID>）；不帶 head 的「續做」、寫在舊段的裁決不算。

## Reply

## 退回第 4 次（head 554d4872183600a7a44e5c1b7779a0353b78305b）
**來源：** 推進器：分支 `D-284-swe-20262418` 的 PR #813 第 4 次退回：CI FAIL（run 51694998185）
**先前退回的 head：** 243916fe94e8、40c83b8341a5、baef5d32dfc2（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 5 次（head 7a2b70f129b3a60b7a310e371abfa38084611029）
**來源：** 推進器：分支 `D-284-swe-20262418` 的 PR #813 第 5 次退回：review agent FAIL
**先前退回的 head：** 243916fe94e8、40c83b8341a5、554d48721836、baef5d32dfc2（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 6 次（head 0107ebb7b65fff0515da7c40787cbda0bcd9e7d9）
**來源：** 推進器：分支 `D-284-swe-20262418` 的 PR #813 第 6 次退回：review agent FAIL
**先前退回的 head：** 243916fe94e8、40c83b8341a5、554d48721836、7a2b70f129b3、baef5d32dfc2（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 6 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。

## 退回第 7 次（head 2556936c559ab1d07fa6d7b6769792fe22e22a11）
**來源：** 推進器：分支 `D-284-swe-20262418` 的 PR #813 第 7 次退回：review agent FAIL
**先前退回的 head：** 0107ebb7b65f、243916fe94e8、40c83b8341a5、554d48721836、7a2b70f129b3、baef5d32dfc2（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-verify-fail.md）
**已達輪數上限 6：** 推進器不開 swe 修正，等 lead 對本 head 裁決（本 PR 已有效續做 0／2 次）。
**lead 要寫：** 在本段之後另起一行 `**裁決：** 2556936c559ab1d07fa6d7b6769792fe22e22a11 續做|作廢|排除 <理由>`；只對 head 2556936c559a 有效（不帶 head、寫給別的 head 或寫在本段之前的裁決都不算）。續做 → 推進器在同一分支再開 swe、再給 3 輪；分支一再與 main 衝突時優先作廢並從最新 main 重開分支。

**裁決：** 2556936c559ab1d07fa6d7b6769792fe22e22a11 續做 理由：同一 PR 第 1 次續做（有效次數 1／2）。PR 為 D-284（子代理 worktree 不改主 session 目錄）的必要前置，且 PR 目前 mergeable CLEAN；第 4～7 輪的缺陷皆為同一設計（EnterWorktree 不再 set_current_dir）造成的 cwd 面向副作用，屬可修範圍，不屬需求不清。續做範圍限定：swe 須在同一輪內一併處理 `D-284-verify-fail.md` 全部五段列出的缺陷（子代理刪除主 session 使用中的 worktree；Interrupt hook 的 cwd 仍取行程目錄（turn_interrupt.rs:48）；statusline `sh -c` 未設 current_dir（statusline/exec.rs:50-64）；ExitWorktree remove 後行程目錄停在已刪目錄（exit_worktree_tool.rs:161））。每項附測試並先在未修正程式上失敗，本機 cargo check／cargo test 通過後才重推。下一退回若仍出現同類 cwd 副作用，下次裁決改為作廢，不再續做。

## 退回第 8 次（head 09245f5df24a140f0e87558bd8a41f56f8e4788f）
**來源：** 推進器：分支 `D-284-swe-20262418` 的 PR #813 第 8 次退回：review agent FAIL
**先前退回的 head：** 0107ebb7b65f、243916fe94e8、2556936c559a、40c83b8341a5、554d48721836、7a2b70f129b3、baef5d32dfc2（退回紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/D-284-verify-fail.md）
**自動續做：** 推進器已繼續派 swe（至多到第 9 輪後停下交 lead）；lead 要作廢／排除請以 pr_close.py 關閉。
