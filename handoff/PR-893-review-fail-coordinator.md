**Task ID:** PR-893-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #893（`pr/pkill-guard`，https://github.com/wusung/oh-my-moda/pull/893）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-893-review.md 的 Reply 區。
2. 要修：在原分支 `pr/pkill-guard` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 87977d35378acb52108faa0b1ec53a3d79653619）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `87977d35378acb52108faa0b1ec53a3d79653619`；handoff/PR-893-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-893-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-893-review.md）]
> **Head：** 87977d35378acb52108faa0b1ec53a3d79653619
> **Review：** FAIL
> - scripts/hooks/ommd-run-guard.sh:53｜實作缺陷｜`[[ ${cmd##*/} == @(pkill|killall) && ... ]]` 用 extglob 寫法，但 ommd-run-guard 與所載入的 lib-hook.sh 皆未執行 `shopt -s extglob`；非互動 bash 預設關閉 extglob，`@(pkill|killall)` 退化為字面比對，永遠不等於 `pkill`/`killall`，所以過寬的 pkill／killall 攔截完全不生效。輸入 `pkill -f "ommd"` → 預期攔截，實際放行；與 commit 宣稱（擋下過寬的 pkill／killall）及 scripts/tests/hooks-test.sh 新增的 expect deny 測試相反，AC 未達成。
> **備註：**
> - checks.md 列出的「疑似憑證」（guards.md:10/14、lib-hook.sh:177、hooks-test.sh:820/821）皆為既有文件／測試中的憑證路徑名（master_key、echo cred），非本 PR 新增，也非實際金鑰外洩，不列為 FAIL。
> - lib-hook.sh:22-23 將 pkill/killall 加入 Perl $DET 僅為旗標標記，無害；真正攔截邏輯在 ommd-run-guard.sh:53，待修正 extglob 後方生效。
> - 建議修正：在 ommd-run-guard.sh 載入 lib-hook.sh 後、逐簡單指令迴圈前加入 `shopt -s extglob`，或將 `@(pkill|killall)` 改為 `[[ ${cmd##*/} == pkill || ${cmd##*/} == killall ]]` 避免相依 extglob。
> - 殘留風險（非必須）：`pkill -f "[o"` 此類非合法 ERE 的樣式會因 grep 錯誤碼被 `!` 翻轉而放行（失敗開啟），可在修正 extglob 後一併評估。

## 退回（head 52b5b5f2b23ee661b59346bd83041441fb8382a2）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `87977d35378acb52108faa0b1ec53a3d79653619`；handoff/PR-893-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-893-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `52b5b5f2b23ee661b59346bd83041441fb8382a2`；handoff/PR-893-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-893-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-893-review.md）]
> 
> **Head：** 52b5b5f2b23ee661b59346bd83041441fb8382a2
> **Review：** FAIL
> - scripts/hooks/ommd-run-guard.sh:53｜實作缺陷｜`[[ ${cmd##*/} =~ ^(pkill|killall)$ && ... ]]` 迴圈內用 `! grep -qE -- "$w" <<<"$LIVE"`：樣式匹配到常駐行程（ommd、claude、cargo test…）時放行，不匹配時才攔截，條件反了。輸入 `pkill -f "ommd"` 會匹配 LIVE 中的 `ommd` → 實際放行，過寬 pkill／killall 攔截完全不生效；與 commit 87977d353「擋下過寬的 pkill／killall」及 scripts/tests/hooks-test.sh 新增的 expect deny 測試相反，AC 未達成。
> - scripts/hooks/ommd-run-guard.sh:53｜實作缺陷｜`${HW[@]:HH+1}` 會把選項後的非樣式字（如 `pkill -TERM -f "sleep 30117"` 的 `sleep`、`30117`）也當樣式檢查，導致本該放行的非過寬 pkill 被誤攔；與 hooks-test.sh 新增的 expect allow 測試（`pkill -f "/w/ommd-sandbox/…/stub.py"`、`pkill -f "SA-051.sh"`、`pkill -TERM -f "sleep 30117"`）相反。
> 
> **備註：**
> - checks.md 列出的「疑似憑證」（guards.md:10/14、lib-hook.sh:177、hooks-test.sh:820/821）皆為既有文件／測試中的憑證路徑名（master_key、echo cred），非本 PR 新增，也非實際金鑰外洩，不列為 FAIL。
> - lib-hook.sh:22-23 將 pkill/killall 加入 Perl $DET 僅為旗標標記，無害；真正攔截邏輯在 ommd-run-guard.sh:53，待修正後方生效。
> - 建議修正：將 `! grep -qE -- "$w"` 改為 `grep -qE -- "$w"`（匹配到常駐行程樣式才攔截），並只檢查 `-f` 後的樣式參數／跳過選項字，使 `pkill -f "ommd"` 被攔、`pkill -f "/w/…/stub.py"` 被放行。

## Reply

**Done：** PR #893（pr/pkill-guard）已由 chat 接手修正並重推（head dadfa77399f1），與 main 的衝突解決、重推與重新 review 由 chat 自行處理；coordinator 不再改動或重推該分支。本單結案。