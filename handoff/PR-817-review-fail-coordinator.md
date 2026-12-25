**Task ID:** PR-817-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #817（`pr/no-release`，https://github.com/wusung/oh-my-moda/pull/817）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-817-review.md 的 Reply 區。
2. 要修：在原分支 `pr/no-release` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head dfbe78084e71827eecf4554e772979396b1e4e73）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `dfbe78084e71827eecf4554e772979396b1e4e73`；handoff/PR-817-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-817-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-817-review.md）]
> 
> **Head：** dfbe78084e71827eecf4554e772979396b1e4e73
> **Review：** FAIL
> - scripts/pump.sh｜實作缺陷｜部署後的 changelog／版本更新流程未配合 main 版號。輸入：`deploy-ommd.sh --main` 成功，deployed.json 的 semver 為 `0.12.0-main.g<sha9>`。結果：規則 14（scripts/pump.sh:473-477）照舊推 PM 執行 RELEASE-NOTES-procedure-pm.md，其步驟 5 執行 `announce.py v0.12.0-main.g<sha9>`，scripts/py/release_notes.py:35 的 `TAG_RE` 只接受 `vX.Y.Z[-rc.N]`，scripts/py/announce.py:148-149 回 `ANNOUNCE FAIL tag 格式不符`。每次 main 部署的【版本更新】都送不出。須讓 announce.py 支援 main 版號，或停用並改寫該流程（含程序單與 release.md）。
> - scripts/py/deploy_main.py｜實作缺陷｜`--rollback` 掉的程式會被自動裝回。狀態：部署含程式變更的 commit A 後執行 `deploy-ommd.sh --rollback`（deploy-hold＝A），之後 main 合入只改 scripts 的 commit B（ci.yml release-bin 在 `scripts == 'true'` 時也建置）。結果：scripts/py/deploy_main.py:61-73 只以目前部署對本機 main 頂端比程式差異（A 的變更使差異非空），hold 只比對 sha 相等（B≠A），於是回 `GO B`，含 A 程式的執行檔在下一輪被裝回。也與 release.md 首節「只部署 crates／Cargo.*／toolchain 有變動的較新 commit」「--rollback 掉的版本不自動裝回」不符。須比對目標 commit 相對於被還原版本是否有程式變動，並補測試。
> 
> 其餘核對項目（停用 release.sh、移除兩個 workflow、移除出版啟動點、main 版號的部署驗證路徑、不打 tag）未發現阻擋合併的缺陷。本次為唯讀審查，未執行任何測試。
> 
> **備註：**
> - scripts/regress-acceptance.sh:53 的回歸基準取「上一個正式版」tag；不再出正式版後基準固定在最後一版。`.prev` 換成 main 建置後，第 69 行的版號格式比對不接受 `-main.`，找不到基準執行檔，新納管腳本的既有缺口可能被判為新失敗。
> - ci.yml：某個已通過 build／test 的 commit 若 release-bin 或 lint 失敗，後續只改文件的 push 不會重建；deploy_main.py 回 SKIP 而非 FAIL，不會通知 triage。
> - scripts/py/deploy_main.py:78 的 `ids` 只增不減，使 deployed.json 的 tasks、DEPLOYMENTS.md 與部署 commit 訊息持續變長。
> - 仍有舊出版敘述：SKILL.md 的 description、流程圖與第 57 條附近、scripts/lib-roles.sh:290 批次單的「batch-done.sh 觸發 release.sh 出版」、deploy-ommd.sh 檔頭第 14 行「手動部署 main／不帶 SEMVER_SET」段落、ci.yml 中 release-bin 的 next-rc.sh 註解。
> - ci.yml 的 main 版號基底 `0.12.0` 為寫死值。

## 退回（head 9f1279973ec8b09282f042dd2aa37ed76b7a00b4）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `dfbe78084e71827eecf4554e772979396b1e4e73`；handoff/PR-817-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-817-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `9f1279973ec8b09282f042dd2aa37ed76b7a00b4`；handoff/PR-817-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-817-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-817-review.md）]
> 
> **Head：** 9f1279973ec8b09282f042dd2aa37ed76b7a00b4
> **Review：** FAIL
> 
> - scripts/py/regress_line.py｜實作缺陷｜新版號 `0.12.0-main.g<sha9>`（.github/workflows/ci.yml release-bin）使驗收回歸吞掉新失敗。推進器規則 6b 照常對主部署紀錄啟動 scripts/regress-acceptance.sh；第 52 行 `SVL=${SVL%-rc.*}` 只去 rc 尾碼，SVL 成為 `0.12.0-main.g<sha9>` 並以 `--line` 傳入。scripts/py/regress_line.py:190（`applicable`）呼叫 `ver_key(line)`，第 180 行執行 `int("0-main")` 拋 ValueError（驗收檔有帶版號標題的判定即觸發，例 oh-my-moda/docs/acceptance/D-020.md）。regress-acceptance.sh:113 的 `if ! av=$(… verdict …)` 把 exit 1 當成「尚未驗收通過，不擋」，該任務不進 `newfail`，不寫 REGRESS-<hash>-triage.md：已驗收功能壞掉時沒有任何通知。同一原因，第 147 行（`pick_base`）在需要退回找基準報告時也會拋例外，`prev` 變空。
> 
> 上述缺陷以讀碼確認，本 tab 只讀、未實際執行。修正方向：main 版號在回歸路徑正規化為 `X.Y.Z`，並處理各 main 版號解析後排序鍵相同的問題（`same_line_rows` 第 247 行要求 `v < cur`，只改 SVL 會讓 `regressed` 對 main 對 main 的比較永遠查不到先前 PASS）；補一個 semver 為 `-main.g…` 的回歸測試。
> 
> 其餘核對項目未發現需列 FAIL 的問題：release.sh 停用閘門、三個啟動點移除、`deploy-ommd.sh --main` 的版號與來源驗證、`--rollback` 後不裝回。main 的 CI 基準取最近一次實跑通過的 run（scripts/ci-diff-base.sh），被 concurrency 取代的程式 push 不會漏建。
> 
> **備註：**
> - scripts/py/deploy_main.py 的 `newest_main` 依 artifact `created_at` 取最新；重跑舊 run 會讓舊 commit 排最前，結果是「不降版」SKIP，較新的版本要等下一次建置才部署（推測情境，未重現）。
> - scripts/lib-roles.sh 的批次派工單文字仍寫「batch-done.sh 觸發 release.sh 出版」（批次流程已停用，屬文件小錯）。
> - ci.yml 的基底版號 `0.12.0` 寫死，之後不會自行前進（設計取捨）。

## Reply

### Reply（agent 2026-12-25）

**修正（本機，未推送）：** worktree `oh-my-moda-wt/pr-no-release`，分支 `pr/no-release`，commit `9f1279973`（建立在 dfbe78084 之上，只動 scripts/py/deploy_main.py、scripts/pump.sh、scripts/tests/deploy-ci-test.sh）。
1. deploy_main.py（rollback 掉的程式會被裝回）：hold 不再只比 sha；目標 commit 的 CODE 路徑與被還原版本相同 → SKIP；有程式修正的 commit 仍 GO。測試 deploy-ci-test 16f（176 OK）。
2. pump.sh 規則 14（main 版號送 announce 失敗）：semver 含 `-main.` 時不推 PM 寫 changelog。
未處理的備註（PASS 項目，未改）：regress-acceptance 基準、ci.yml 失敗後不重建、deploy_main ids 只增、舊出版敘述、0.12.0 寫死。

**未完成：** 推送到 PR head。pr-open.sh 在本 agent session 被 hook 擋下（只允許 coordinator 執行），未重推，未用其他方式推送，未 gh pr merge。
**下一步（需 coordinator）：** 在主 tree 執行 `scripts/pr-open.sh pr/no-release "<標題>" <說明檔>` 重推 9f1279973，等新 review；PASS 後由 pr-merge.sh 合併。

### Reply（agent 2026-12-25，第二輪）

**修正（本機，未推送）：** `pr/no-release` 壓成單一 commit `61eabe648`（base 38246d2e5，tree 含以下全部修正）。
- scripts/py/regress_line.py：`ver_key` 去掉 `-main.g<sha9>`／`-rc.N` 後綴再比較，修正 `int("0-main")` 拋例外吞掉驗收回歸。單元測試 MainVersion（2 項）加入 test_regress_line.py；test_regress* 全套 OK。
- 第一輪修正仍在：deploy_main.py rollback 不裝回、pump 規則 14 main 版號不推 changelog（grep 判斷，避開 bash_lint 的 jq 規則）。
- regress-acceptance.sh 本 commit 不改動（曾改 SVL 行，因含 jq 被 bash_lint 擋，已還原）。
- 檢查：bash_lint（38246d2e5..HEAD）OK、module_lint OK、deploy-ci-test 176 OK、pump-blocker 138 OK（第一輪結果，之後程式未改動）。

**未完成：** 推送到 PR head 仍需 pr-open.sh；本 agent session 不能執行，未推送、未 gh pr merge。
**需 coordinator：** `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-open.sh pr/no-release "<標題>" <說明檔>`（壓縮歷史後為強制更新，pr-open 會先刪遠端再推）。

**進度（coordinator 2026-12-25 15:20）：** PR #817 已關閉，由 #818 取代。#817 兩輪 FAIL 項（deploy_main rollback 重裝、pump 規則 14 main 版號、regress_line int("0-main") 例外）的修正已在 #818 分支（含 MainVersion 測試）。待 #818 新 review PASS 後寫 Done。

**進度（coordinator 2026-12-25 16:28）：** PR #817 已關閉，由 #818 取代；#817 的 FAIL 修正已在 #818 分支。待 #818 新 review PASS 後寫 Done。本輪無新進展。

### Done（coordinator 2026-12-25 18:30）
**Done：** #817 已關閉，兩輪 FAIL 的修正已併入 #818 並合併（含 MainVersion 測試）。
