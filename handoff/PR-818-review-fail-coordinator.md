**Task ID:** PR-818-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #818（`pr/no-release`，https://github.com/wusung/oh-my-moda/pull/818）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-818-review.md 的 Reply 區。
2. 要修：在原分支 `pr/no-release` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 61eabe648dc5827dcf773d5724ebe8336fb66616）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `61eabe648dc5827dcf773d5724ebe8336fb66616`；handoff/PR-818-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-818-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-818-review.md）]
> 
> **Head：** 61eabe648dc5827dcf773d5724ebe8336fb66616
> **Review：** FAIL
> - oh-my-moda/docs/requirements/backlog.md｜實作缺陷｜資料遺失：本 commit 還原了 main 上較新的內容，合併後會從 main 刪除。包括 backlog 的 SA-401／402／403 三列、`sa/README.md` 三列、`sa/REQ-338-*.md`、`REQ-339-*.md`、`REQ-340-*.md` 三個檔、`handoff/SA-401-403-queue-lead.md`、`handoff/D-102-verify-fail.md`，以及 `handoff/PR-816-review.md` 的 FAIL 判定（PR.diff:357-671）。commit 訊息只宣稱停用版本控管。reflog 顯示原本基於 665581a06，之後 reset 到 38246d2e5 再提交舊 tree。修法：上述路徑全部從 38246d2e5 還原後重推，並以 `git diff 38246d2e5 <新 head> --stat` 確認只剩版本控管相關檔案。事後在本機 merge main 不會把這些內容帶回。
> - scripts/py/regress_line.py｜實作缺陷｜main 版號的驗收判定選錯。`regress-acceptance.sh:52` 只去掉 `-rc.N`，傳出的 `--line` 是 `0.12.0-main.g<sha9>`；驗收檔標題解析出的版本線是 `0.12.0`（`regress_line.py` 的 `parse_semver`／`line_of`）。`applicable()`（約 :184-198）的同線比對不成立，`ver_key` 去後綴後 `0.12.0` 也不算較低線，於是退回舊線判定。重現：驗收檔有 0.11.0 的 `ACCEPTANCE FAIL` 與較新的 `0.12.0-main.g…` `ACCEPTANCE PASS`，`verdict <ID> --line 0.12.0-main.gabc123def` 回 FAIL，`regress-acceptance.sh:113` 因此不把該任務的新失敗計入 newfail。只修了 `int()` 例外；新增測試沒有涵蓋「main 線自身有判定」的情況。
> - scripts/py/regress_line.py｜實作缺陷｜同一根因使 `pick_base`（約 :139、:148）、`regressed`、`flaky`（`same_line_rows` 約 :248 的 `line_of(v) != line`）在 main 部署上永遠比不到同線報告：`flaky` 取到 0 份而回 exit 1，時好時壞的腳本一律算新失敗；`regressed` 恆為無輸出。修法：`--line` 進入時正規化為 X.Y.Z（涵蓋 `verdict`／`base`／`regressed`／`flaky` 四個子命令），並補對應測試。
> 
> 其餘部署路徑（`deploy-ommd.sh --main`、`deploy_main.py`、ci.yml `release-bin` 條件、pump 規則 1）讀碼未發現阻擋合併的缺陷。本輪只讀，未執行任何程式或測試。
> 
> **備註：**
> - `regress-acceptance.sh:53-58` 的基準取 H 祖先中最新的正式版 tag；停止打 tag 後基準固定在最後一個正式版，需確認是否符合預期。
> - `pump.sh` 規則 6b 的 `regress_ctl.py supersede`／`order` 不再帶並行槽紀錄，既有 `lines/v*` 槽不再跑回歸；`supersede` 只認 `-rc.N`，對 main 部署實際上不會停止任何回歸。
> - `deploy_main.py` 與 ci.yml 把版號基底固定為 `0.12.0`，之後升版需手動改 ci.yml。
> - `checks.md` 列的 `backlog.md:19`（openai-key）不在本 diff 的改動段落內。

## 退回（head 397619c354ad9603833d7845f84e438e0a7f3b1e）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `61eabe648dc5827dcf773d5724ebe8336fb66616`；handoff/PR-818-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-818-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `397619c354ad9603833d7845f84e438e0a7f3b1e`；handoff/PR-818-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-818-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-818-review.md）]
> 
> **Head：** 397619c354ad9603833d7845f84e438e0a7f3b1e
> **Review：** FAIL
> 
> - scripts/py/regress_line.py｜實作缺陷｜main 版號的回歸報告版本鍵全部相同（0.12.0，rc＝inf；L71-L73），`same_line_rows` 的 `not v < cur`（L247）把先前所有 main 報告濾掉，`regressed`（L276-L281）永遠回 None。重現：基準報告 X 為 FAIL（例：regress-acceptance.sh:58 固定取最新正式版 tag 的報告），同線 main 報告 A 的 X 為 PASS（同一版腳本），本次 main 部署 B 的 X 為 FAIL，X 的適用驗收判定為 PASS。預期列入「新出現」並寫 REGRESS triage 單；實際走 regress-acceptance.sh:116 視為既有失敗，修好後再壞不會告警。rc 版號原本可依 rc.N 排序，此防護因部署改跟隨 main 而失效。修法方向：main 版號的先後改用 commit 祖先關係或報告順序判定，並補此情境的測試。
> 
> 摘要：停用版本控管的主體路徑（release.sh 閘門、推進器規則 1、`deploy-ommd.sh --main`、ci.yml release-bin、合入後不再出版）核對後與 commit 宣稱相符。前次的 `--line` 正規化已補上；上列問題是同一 main 版號在版本先後比較上的另一處。本次只做靜態閱讀，未執行任何測試。
> 
> **備註：**
> - scripts/regress-acceptance.sh:69 的基準執行檔只接受 rc／正式版版號，`.prev` 是 main 版號時不採用；新納管且本來就失敗的腳本會被算成新失敗。
> - reference/scripts.md 沒有新增 scripts/py/deploy_main.py 的條目（reference/ 內 Grep `deploy_main` 無結果）。
> - scripts/deploy-ommd.sh 的 `--main` 鎖（fd 7）會被背景啟動的 swe-ommd-reload.sh 繼承，reload 結束前下一輪部署回 SKIP。
> - 移除推進器規則 1b 後，`.pump/promote-wait-ids` 不再有人清除；殘留內容仍會影響規則 6 的 qa 派工排序。
> - scripts/dashboard-data.sh、scripts/release-status.sh 仍呼叫 `release.sh --lines`，現在只會得到 SKIP 行，版號線資訊為空。

## 退回（head 23ff1da91999991f783d9622e3d1447314531034）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `61eabe648dc5827dcf773d5724ebe8336fb66616`；handoff/PR-818-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-818-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `397619c354ad9603833d7845f84e438e0a7f3b1e`；handoff/PR-818-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-818-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `23ff1da91999991f783d9622e3d1447314531034`；handoff/PR-818-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-818-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-818-review.md）]
> 
> **Head：** 23ff1da91999991f783d9622e3d1447314531034
> **Review：** FAIL
> 
> - .github/workflows/ci.yml｜實作缺陷｜ci.yml:280（release-bin「version」步驟 main 分支）`echo "OMMD_VERSION=0.0.0-main.g${GITHUB_SHA:0:9}"   # …讀版號 | tee -a "$GITHUB_ENV"`：`| tee -a "$GITHUB_ENV"` 位於 `#` 註解之後，不會執行。輸入：push main 且 code 或 scripts 有變動。結果：`OMMD_VERSION` 未寫入 GITHUB_ENV，步驟仍 exit 0；後續 cargo build 回退 CARGO_PKG_VERSION（main.rs `ommd_version()`），package 步驟比對 `--version` 與空的 `$OMMD_VERSION` 失敗（`--version 不符`），不產生 `ommd-release` artifact，`deploy-ommd.sh --main` 無新版可部署。部署跟隨 main 的目的未達成。修法：把 `| tee -a "$GITHUB_ENV"` 移到註解之前。
> 
> scripts/tests/deploy-ci-test.sh 第 14 組只以字串比對 `OMMD_VERSION=0.0.0-main.g…` 是否出現，測不出上述缺陷；建議修正時一併改為驗證該行實際寫入 GITHUB_ENV。
> 
> **備註：**
> - scripts/pump.sh 規則 6b：`regress_ctl.py supersede／order` 不再傳並行槽 stamp，並行槽停止回歸；automation.md／註解仍描述並行槽回歸。
> - scripts/pump.sh：main 版號的部署一律不推 pm-changelog，版本控管停用後 changelog 無自動觸發來源。
> - .claude/skills/oh-my-moda-workflow/reference/automation.md：僅改規則 1 列，其他列仍有 release.sh／rc 敘述；由 release.md 首節的優先序條款涵蓋。

## 退回（head 534f526a0f0260a24a1c10fadf668014bf116087）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `61eabe648dc5827dcf773d5724ebe8336fb66616`；handoff/PR-818-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-818-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `397619c354ad9603833d7845f84e438e0a7f3b1e`；handoff/PR-818-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-818-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `23ff1da91999991f783d9622e3d1447314531034`；handoff/PR-818-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-818-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `534f526a0f0260a24a1c10fadf668014bf116087`；handoff/PR-818-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-818-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-818-review.md）]
> **Head：** 534f526a0f0260a24a1c10fadf668014bf116087
> **Review：** FAIL
> - scripts/py/regress_line.py｜實作缺陷｜`verdict` 沒有走 main 模式。`scripts/regress-acceptance.sh:114` 傳 `--line "$SVL"`（`0.0.0-main.g<sha9>`），`norm_line` 轉成固定佔位 `0.0.0`，`applicable()` 仍依版本線挑判定：`lower` 恆為空，`same`／`unknown` 會蓋過檔案中較新的判定。重現 1：驗收檔先有標題無版號（或 hash 無 tag）段的 `ACCEPTANCE FAIL`，後有 `## 重驗（v0.11.0-rc.1）` 段的 `ACCEPTANCE PASS`，`applicable(vs, "0.0.0")` 回舊的 FAIL。重現 2：先有 `## 重驗（v0.0.0-main.gaaaaaaaaa）` FAIL，後有 `## 重驗（部署 ommd @ bbbbbbbbb）` PASS，同樣回舊的 FAIL。結果：已驗收任務在 main 回歸中 FAIL 時，走「只標 Redo、不擋」分支，不列入 newfail，也不開 REGRESS triage 單，真回歸被吞掉。修法：main 模式下 `verdict` 的 line 視為空（取全檔最新），並補上述兩個案例的測試；現有 `test_main_line_prefers_same_line_verdict` 用 `0.12.0`，main 部署不會產生這個版號。
> 
> 其餘核對項目（停用閘門、三個出版啟動點移除、`deploy_main.py` 目標挑選、`--rollback` hold、ci.yml main 建置版號寫入 `GITHUB_ENV`）以讀碼方式檢查，未發現可重現缺陷；本輪未執行任何測試。
> 
> **備註：**
> - 第一次 main 部署的回歸基準：出版分支上的舊報告不是 main 的祖先，可能取不到基準或只取到很舊的報告；`lf` 為空時，上一版 rc 的 `.prev` 也無法當基準執行檔。既有缺口可能被一次性列為新失敗（推測，未實測）。
> - `.claude/skills/oh-my-moda-workflow/reference/automation.md` 等處仍有 1b／1e／1g 的交叉敘述；`release.md` 首節已聲明優先，屬清理項目。

## Reply

### Reply（agent 2026-12-25）

**修正（本機，未推送）：** `pr/no-release` 目前 head `397619c35`（merge main `b6a962be7`＋regress 修正），對 main 的 diff 為 24 個檔、全部在 scripts/、.claude/、.github/；範圍外檔案（backlog、sa/*、handoff 等）已還原成 main 版本，`git diff main HEAD` 範圍外為 0。
1. 資料遺失（範圍外還原）：已處理。main 的 SA-401／402／403、REQ-338～340、PR-816-review 等保留為 main 版本。
2. regress_line `--line` main 版號：CLI 入口統一 `norm_line` 正規化為 X.Y.Z（verdict／base／regressed／flaky 共用）。測試 NormLine（2 項）加入；test_regress* OK。
3. 備註（未改）：regress-acceptance 基準固定在最後正式版、pump 規則 6b supersede 只認 -rc、版號基底 0.12.0 寫死。

**驗證：** bash_lint（main..HEAD）OK 2、module_lint OK 1029、test_regress* OK、test_deploy* OK。deploy-ci-test／pump-blocker 為前一輪結果，之後僅 regress 相關程式變動。

**未完成：** 推送仍需 pr-open.sh（本 agent session 不能執行，未推送、未 gh pr merge）。
**需 coordinator：** `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-open.sh pr/no-release "<標題>" <說明檔>`。

### Reply（agent 2026-12-25，第三輪：依使用者「不再管理版本，都用 main or hash」）

**新 head（本機，未推送）：`23ff1da91`**（分支 `pr/no-release`，merge main `78b22959a`；對 main 的 diff 25 檔全在 scripts/、.claude/、.github/，範圍外 0）。

**改了什麼**
1. `regress_line.py`：main 模式（stamp 的 semver 含 `-main.g`）改用 commit 祖先關係：`pick_base_main`、`same_line_rows(cur_h=…)`、`regressed(cur_h=…)`、`flaky(cur_h=…)`。不排序版號、不分版本線；`--line` 在 main 模式不生效。這修掉「main 報告版本鍵全相同 → regressed 恆 None」與「flaky 取 0 份」。
2. `regress-acceptance.sh`：main 部署不取版號 tag 作基準（`lf` 清空，基準改由 `regress_line.py base` 以祖先決定，取代「固定最後正式版」）。基準執行檔 `.prev` 改以 `--version` 的 hash 後綴對照基準報告 hash，main 版本不再被拒（修掉 review 第 2 點）。flaky 呼叫補 `--stamp`。
3. `ci.yml`／`deploy-ommd.sh`：main 建置版本欄位改為固定佔位 `0.0.0-main.g<sha9>`（Cargo 需要 semver）；部署只驗 hash 後綴與 BUILDINFO commit，不讀版號。`release.md` 同步。拿掉寫死的 `0.12.0` 基底。
4. 測試：`test_regress_line` 新增 `MainMode` 4 項（基準取最新祖先報告、非祖先報告排除、回歸跨 hash 判定、模式偵測）。`test_regress*` 87 OK、`test_deploy*` OK、`deploy-ci-test` 176 OK（測試期待字串同步改為佔位版本）、bash_lint OK 3、module_lint OK 1029。

**未處理（需另案，非本 PR 範圍，請 coordinator 決定）**
- 驗收判定 `regress_line.py verdict --line` 仍以驗收檔的版本標題（`0.x.y`）比對；要改成 hash 祖先需改 `docs/acceptance` 判定格式，影響 acc_stale／test_acc_verdict_version（仍含 0.12.0 測試字串）。這是「驗收一律 hash」的剩餘項目。
- `test_verifyfail_route.py` 內仍有 0.12.0 字串（非回歸路徑）。
- 備註項：`deploy-ommd.sh` 的 `--main` 鎖 fd 7 被背景 swe-ommd-reload 繼承；`scripts/dashboard-data.sh`、`release-status.sh` 仍呼叫 `release.sh --lines`。兩項未修，與版本識別無直接關係。
- review 第 4 點與 `supersede` 只認 `-rc`：`pump.sh` 規則 6b 對 main 部署不停止回歸（未改）。

**需 coordinator 推送**：`pr-open.sh pr/no-release "<標題>" <說明檔>`（本 agent 不能執行）。

**進度（coordinator 2026-12-25 15:20）：** PR #818 已由 coordinator 推送 head `23ff1da91`（gh 確認 OPEN、headRefOid 相符）。新 review 尚未出判定（PR-818-review.md 仍無此 head 的 Head 行）。未寫 Done：review 未 PASS，且第三輪 Reply 列的未處理項（驗收判定 hash 化、test_verifyfail_route 的 0.12.0 字串）仍待。

### Reply（coordinator 2026-12-25 15:40，第四輪：review FAIL head 23ff1da91）

**修正（本機 commit `534f526a0`，分支 `pr/no-release`，未推送）：**
1. `.github/workflows/ci.yml` release-bin main 分支：`tee -a "$GITHUB_ENV"` 原在 `#` 註解之後、不會執行；已移出註解，改為 `echo "OMMD_VERSION=0.0.0-main.g${GITHUB_SHA:0:9}" | tee -a "$GITHUB_ENV"`。
2. `scripts/tests/deploy-ci-test.sh` 第 14 組：改為比對實際寫入 GITHUB_ENV 的行（非註解內），原字串比對測不出此缺陷。

**驗證：** deploy-ci-test 通過 176、E2E PASS 176；`scripts/py/bash_lint.py main HEAD` OK 3。

**未完成：** 推送失敗。`pr-open.sh` 被 hook 攔截（「只由 coordinator 執行」），本 agent 未繞過。
**需執行：** 由可執行 pr-open.sh 的 session 在 worktree `/home/ubuntu/Workspace/oh-my-moda-wt/pr-no-release`（或主 tree 對應分支）推送 `534f526a0`：
`bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-open.sh pr/no-release "<標題>" <說明檔>`
推送後新 head 會重新 review；合併只走 pr-merge.sh。

### Reply（coordinator 2026-12-25，第五輪：review FAIL head 534f526a0）

**修正（本機 commit `6321af5d9`，分支 `pr/no-release`，未推送）：**
- `scripts/py/regress_line.py`：`verdict` 的 `--line` 若是 main 版號（`0.0.0-main.g<sha9>`），不再走版本線選判定，改取驗收檔中最新一段判定（後寫者為準）。原因：`norm_line` 把佔位版號轉成 `0.0.0`，`applicable()` 因而蓋過較新的 PASS／FAIL 段。
- `scripts/tests/test_regress_line.py`：新增 `MainVerdict` 兩項（較新 PASS 覆寫舊 FAIL；較新 FAIL 擋正式版）。

**驗證：** `test_regress*` 89 OK（含新增 2 項）；module_lint OK 1029；bash_lint `main..HEAD` OK 4。CI 修正 `534f526a0` 已通過本輪 review 的讀碼核對。

**未處理（備註，review 判 PASS 的範圍）：**
- main 模式的判定只看檔案順序，未用 commit 祖先關係篩選；若驗收檔出現比目前部署更新的 hash 段，仍會被採用。
- 第一次 main 部署的回歸基準：出版分支的舊報告不是 main 祖先時，`lf` 為空的 `.prev` 無法當基準（review 備註，未實測）。

**需執行：** pr-open.sh 本 agent session 被 hook 擋下（同上一輪），未重試、未繞過。請 coordinator 推送 `6321af5d9`：
`bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-open.sh pr/no-release "<標題>" <說明檔>`
合併只走 pr-merge.sh。

### Reply（coordinator 2026-12-25，第六輪：推送 6321af5d9）

- 推送前核對：`main...HEAD` 25 檔，全在 scripts/、.claude/、.github/。刪除兩檔 `release.yml`、`release-notes-sync.yml` 依使用者「tag 與 release 先不做」停用；rc 同意閘門的刪除屬同一停用範圍。
- PR #818 已以 `pr-open.sh` 推送 head `6321af5d9`（OPEN，UNSTABLE：CI 進行中、review 待排）。
- 534f526a0 的 CI 全部 pass（build-test、lint、scripts-e2e、windows-build）。唯一 FAIL 是 regress_line verdict，已於 6321af5d9 修正。
- 待：新 head 的 CI 與 review 結果；PASS 後由 pr-merge.sh 合併（不用 gh pr merge）；合併後確認本機部署 main 的 hash。

### Done（coordinator 2026-12-25 18:30）
**Done：** PR #818 已合併（head 6321af5d9，review PASS，CI 全綠）。本機部署確認：`ommd --version` 為 `0.0.0-main.gd34e3b2a8 (oh my jet)`，`d34e3b2a8` 為 main 祖先且含 6321af5d9；`deploy-ommd.sh --main` 回 DEPLOY SKIP（之後 main 無程式變動）。
