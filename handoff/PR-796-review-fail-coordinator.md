**Task ID:** PR-796-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #796（`pr/proc-hidden`，https://github.com/wusung/oh-my-moda/pull/796）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-796-review.md 的 Reply 區。
2. 要修：在原分支 `pr/proc-hidden` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 53f4844b06eb82f153ebdc15356e5c594b91b998）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `53f4844b06eb82f153ebdc15356e5c594b91b998`；handoff/PR-796-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-796-review.md）]
> 
> **Head：** 53f4844b06eb82f153ebdc15356e5c594b91b998
> **Review：** FAIL
> - .claude/skills/oh-my-moda-workflow/reference/lifecycle.md｜實作缺陷｜wt-cleanup 分類新增「讀不到 cwd／exe 的同使用者行程（D-187）」→ ACTIVE／EXEMPT，但 lifecycle.md §7（312–317 行）仍只定義 cwd 與行程 cwd；scripts.md 的 wt-cleanup 列寫明「依 lifecycle.md §7 分類」，本 PR 只改 scripts.md 與 automation.md，未同步 §7。
> - scripts/py/wt_target_gc.py｜需求待釐清｜第 251 行 covering 檢查先於 2026-12-23 孤兒 ommd 例外執行：孤兒 ommd（ppid=1、無 pane）若讀不到 cwd／exe 且 PWD 在 worktree 內，target 會 KEEP 直到行程結束，而孤兒可能長期殘留，與該例外「不算使用中」的目的衝突。需裁決：孤兒例外是否優先於 D-187 證據，或維持 KEEP 並改由 coordinator 清除殘留行程。
> - scripts/py/proc_guard.py｜需求待釐清｜第 64 行：無任何證據的 ommd 涵蓋全部路徑。單一此類行程會使 wt-cleanup（全部 worktree 皆 ACTIVE）、tmp_gc、sandbox_gc、wt_target_gc 全數 KEEP，包含磁碟壓力模式；park_wait 對此類 worktree 的 HOLD 亦無上限。需裁決：壓力模式是否允許忽略無證據 ommd，以及停放 HOLD 是否設上限。
> 
> 已讀完 PR.diff（524／45，17 檔）與 checks.md、files.txt。proc_guard 判準（同 uid、cwd／exe 其一讀不到、證據路徑推導）、covers 的上下層語義、wt-cleanup 的 UNKCOV／ALL 失敗降級、各呼叫端的 probe 路徑與假 /proc 測試 fixture 逐項核對，未發現邏輯錯、吞錯或引號跳脫錯誤；未發現繞過 hooks、git-guard、merge-guard、權限設定，亦無憑證或備份檔。判 FAIL 的依據是 lifecycle.md §7 未同步；兩項需求待釐清需 lead 或使用者裁決語義，不影響實作錯誤判定。本次為唯讀審查，未執行測試。

## 退回（head 9e930308f4bfcc4e044213890005b2016a05db14）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `53f4844b06eb82f153ebdc15356e5c594b91b998`；handoff/PR-796-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `9e930308f4bfcc4e044213890005b2016a05db14`；handoff/PR-796-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-796-review.md）]
> 
> **Head：** 9e930308f4bfcc4e044213890005b2016a05db14
> **Review：** FAIL
> - scripts/py/proc_guard.py｜實作缺陷｜unknowns() 在 proc 列舉失敗時回傳 []，covers 子命令因此 exit 0 且無輸出；檔頭與 scripts.md 規定 covers 失敗須視為全部涵蓋（exit 2）。wt-cleanup.sh 的 `|| UNKCOV=ALL` 只在非零退出時生效，/proc 不可列舉時 D-187 保護整段失效、worktree 可能被刪。sandbox_gc.py、tmp_gc.py 另有 /proc 失敗的 fail-closed 檢查，wt-cleanup.sh 沒有。修正：列舉失敗時 raise 或回 exit 2，並補測試。
> - scripts/py/proc_guard.py｜需求待釐清｜無證據的非 ommd 同使用者行程不涵蓋任何路徑（理由：避免系統守護程序造成清理永久停擺），與「不確定就不刪」原則衝突。若此類行程的 cwd 實際在 worktree 內且 PWD／argv 無證據，worktree 仍會被刪。需確認採用哪一種取捨。
> - scripts/py/wt_target_gc.py｜需求待釐清｜D-187 覆蓋判定位於 judge 內孤兒 ommd 例外之前。讀不到 exe 的孤兒 ommd 只要 PWD／argv 在 worktree 內即 KEEP，2026-12-23 為解除約 30 個 target/ 常駐所加的例外對這批行程失效。需確認此結果是否為預期（target/ 會保留到行程結束）。
> 
> 判定依據：改動方向與 commit 宣稱一致（讀不到 /proc 連結的行程不視為閒置，D-187）；reference（scripts.md、automation.md）已同步；未見繞過 hooks、git-guard、merge-guard 或權限設定；未見憑證外洩與備份暫存檔。checks.md 列出的 hooks-test.sh:788–789 的 moda-master-key 不在本 PR diff 內（既有行）。阻擋點僅為第一項（實作缺陷），其餘兩項為設計取捨，不阻擋修正後重推。review tab 為只讀，未執行測試。

## Reply
