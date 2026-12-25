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

## 退回（head b16db714b507608883b455ed71bdf4557b88115f）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `53f4844b06eb82f153ebdc15356e5c594b91b998`；handoff/PR-796-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `9e930308f4bfcc4e044213890005b2016a05db14`；handoff/PR-796-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `b16db714b507608883b455ed71bdf4557b88115f`；handoff/PR-796-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-796-review.md）]
> 
> **Head：** b16db714b507608883b455ed71bdf4557b88115f
> **Review：** FAIL
> - scripts/py/wt_target_gc.py｜需求待釐清｜judge 約第 251 行的 D-187 證據檢查先於 busy_procs 的孤兒 ommd 例外執行：孤兒 ommd（ppid＝1、exe 讀不到）若 PWD／cmdline 證據落在 worktree 內，該 target 恆為 KEEP，等同 2026-12-23 GC-backport-target 修掉的「約 30 個 target/ 永遠 KEEP」情況再現。scripts.md 同時保留「孤兒 ommd 例外」文字，未說明證據涵蓋時孤兒是否仍阻擋。請 coordinator 裁決：孤兒 ommd 證據是否豁免（維持 fail-closed 或恢復 TARGET），並同步更新 scripts.md 該列。
> 
> 本次審查範圍為 18 個檔、+525／-46，對應 commit 9e930308f（hooks-test fixture）與 53f4844b0（D-187：讀不到 /proc 連結的行程不視為閒置）。D-187 判準、覆蓋規則（證據須等於或在候選之下，家目錄類上層證據不涵蓋子路徑）、無證據 ommd 涵蓋全部、非 ommd 守護程序不涵蓋、wt-cleanup 的 UNKCOV 失敗即 ALL（fail-closed）、tmp_gc／sandbox_gc／wt_sweommd／park_wait 的接線與假 /proc 測試均與 commit 宣稱一致，未見實作錯誤。未改動 scripts/py/pr_policy.py，無資源類／策略面路徑。自動檢查的「疑似憑證」hooks-test.sh:789–790 位於本 PR diff 之外（diff 僅改第 39 行），屬既有內容；本審查工具無法讀取 PR head 上該行，未能逐字驗證，建議 coordinator 確認是否為測試用假值。非阻擋的細節：test_wt_target_gc.py 新增的測試同時設定 WT_TARGET_GC_PROC 與 WT_SWEOMMD_PROC，diff 內未見新增程式讀取前者，實際生效者待 coordinator 確認；test_tmp_gc.py 末行補了換行，屬無關的格式變動。

## 退回（head 7c2f27fb57289dcff5d43fead2a37f79fb578595）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `53f4844b06eb82f153ebdc15356e5c594b91b998`；handoff/PR-796-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `9e930308f4bfcc4e044213890005b2016a05db14`；handoff/PR-796-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `b16db714b507608883b455ed71bdf4557b88115f`；handoff/PR-796-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `7c2f27fb57289dcff5d43fead2a37f79fb578595`；handoff/PR-796-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-796-review.md）]
> **Head：** 7c2f27fb57289dcff5d43fead2a37f79fb578595
> **Review：** FAIL
> - scripts/py/wt_target_gc.py｜需求待釐清｜judge() 先以 PG.covering(facts.unk) KEEP，早於 busy_procs 的孤兒 ommd 例外；D-187 後 ommd 的 exe 恆讀不到，原依 exe 判定的孤兒例外對它失效。無證據的 ommd（例：只有 cmdline `ommd --interactive`、無 PWD）會讓 target、sandbox_gc、tmp_gc、wt-cleanup 全部 KEEP，與 2026-12-23 孤兒例外要解的「target/ 永遠 KEEP」相反；wt_target_gc.py 文件頭未同步此順序。需裁決：無證據 ommd 是否維持全域涵蓋，或孤兒 ommd（ppid=1、無 pane）改以證據定位。
> - scripts/py/proc_guard.py｜需求待釐清｜probe() 的證據取自 /proc/<pid>/environ（PWD、OLDPWD、TMPDIR）與 argv，為行程啟動時快照，行程自行 chdir 後不更新。有非空證據但不指向實際所在 worktree 時（例：PWD＝repo 根），covers() 不涵蓋該 worktree，清理仍可刪其下目錄，與 lifecycle §7「不確定就不刪」不一致。需裁決：是否接受此殘餘風險並寫入文件，或改為只要 ommd 證據未排除該 worktree 即涵蓋。
> 
> 已完整讀完 PR.diff（1097 行）與 checks.md、files.txt。未發現明確實作缺陷（測試期望與程式碼一致；reference 文件 scripts.md、lifecycle.md、automation.md 已同步 D-187 分類）。checks.md 列的 scripts/tests/hooks-test.sh:789-790 為既有的負面測試樣本，未在本 PR diff 內，非本 PR 引入。兩項需求待釐清需 coordinator 裁決後重推。

## 退回（head 9bd2e607b01e992f85364bb16cb9e90f251232b4）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `53f4844b06eb82f153ebdc15356e5c594b91b998`；handoff/PR-796-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `9e930308f4bfcc4e044213890005b2016a05db14`；handoff/PR-796-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `b16db714b507608883b455ed71bdf4557b88115f`；handoff/PR-796-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `7c2f27fb57289dcff5d43fead2a37f79fb578595`；handoff/PR-796-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `9bd2e607b01e992f85364bb16cb9e90f251232b4`；handoff/PR-796-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-796-review.md）]
> **Head：** 9bd2e607b01e992f85364bb16cb9e90f251232b4
> **Review：** FAIL
> - scripts/py/sandbox_gc.py｜實作缺陷｜apply() 刪除前重查改為 `S.unknown_procs()`，未傳 `pane_cwds`；規劃時 gather() 經 collect_facts 以 herdr pane cwd 作為證據。重查的證據少於規劃時，若某讀不到 cwd／exe 的行程只靠 pane cwd 涵蓋該沙盒，且 pane 在規劃後才改進入該沙盒，重查不會 SKIP，仍會 rmtree。修正：重查時同樣傳入 pane_cwds（或沿用規劃時的 facts），使重查不弱於規劃。
> - scripts/py/wt_target_gc.py｜需求待釐清｜covers 判定先於孤兒 ommd 例外執行。孤兒 ommd 的 exe 恆讀不到，只要其 PWD／argv／TMPDIR 落在某 worktree 內即 KEEP，須人工清除；無任何證據的 ommd 則涵蓋全部 worktree（wt-cleanup 全部 ACTIVE、各 GC 全部 KEEP）。磁碟 95% 壓力下，這與 2026-12-23 GC-backport-target 修正（孤兒 ommd 不得永久擋住 target 回收）衝突。請 coordinator 確認此裁決仍成立，或改為孤兒 ommd（ppid=1、無 pane）另行判定。
> 
> 驗證範圍：PR.diff 1111 行全部讀完；以讀碼核對 proc_guard 的 covers 語義與 test_proc_guard、test_tmp_gc、test_park_wait、test_wt_sweommd、wt-cleanup-test 的斷言一致。未執行測試（唯讀環境）。checks.md 的 scripts/tests/hooks-test.sh:789–790（moda-master-key）不在本 PR diff 內（diff 僅改第 39 行），非本 PR 引入。依 reference 檔同步性：lifecycle §7、scripts.md、automation.md 規則 2 已同步 D-187 行為。

## 退回（head 4e08aa5a9363ef80c09d56fcc3948373304f48f0）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `53f4844b06eb82f153ebdc15356e5c594b91b998`；handoff/PR-796-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `9e930308f4bfcc4e044213890005b2016a05db14`；handoff/PR-796-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `b16db714b507608883b455ed71bdf4557b88115f`；handoff/PR-796-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `7c2f27fb57289dcff5d43fead2a37f79fb578595`；handoff/PR-796-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `9bd2e607b01e992f85364bb16cb9e90f251232b4`；handoff/PR-796-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `4e08aa5a9363ef80c09d56fcc3948373304f48f0`；handoff/PR-796-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-796-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-796-review.md）]
> 
> **Head：** 4e08aa5a9363ef80c09d56fcc3948373304f48f0
> **Review：** FAIL
> - .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜wt-cleanup.sh 列的 ACTIVE 說明寫「`proc_guard.py evidence`」，但 scripts/py/proc_guard.py 的 CLI 只接受 `list`、`covers`（argparse choices=("list","covers")），照文件執行會失敗；證據判定是模組內部邏輯，不是 CLI 子指令，應改掉該子指令名稱後重推。
> 
> 審查範圍：PR.diff 19 檔（591／47）全部讀完，與 files.txt 一致。commit 宣稱的四項（/proc 不可列舉時 fail closed、D-187 讀不到 cwd／exe 的同使用者行程涵蓋、sandbox_gc 刪前以 pane cwd 重查、wt_target_gc 磁碟壓力下孤兒 ommd 放行）與程式碼一致。test_wt_target_gc 的 pct 語意（DISK_CLEAN_PCT=0 為壓力、101 為 normal）已核對，測試期望與程式一致。checks.md 列的 hooks-test.sh:789-790 為既有的憑證路徑防護測例字串（非外洩），本 PR 未改該段。未執行測試（只讀審查），結論以讀碼為準。修正範圍只有 scripts.md 一行，不需改程式碼。

## Reply

### Reply（coordinator 2026-12-24 23:12:31）

**修正（commit 見 PR）：**
1. lifecycle.md §7 ACTIVE 段同步 D-187 分類（讀不到 cwd／exe 的同使用者行程依證據、ommd 無證據涵蓋全部、非 ommd 無證據不涵蓋）。
2. proc_guard.unknowns：/proc 不可列舉時回傳「涵蓋全部」哨兵（原回 []，wt-cleanup 的 UNKCOV=ALL 失效）。新增測試 test_unlistable_proc_covers_everything。

**需求裁決（coordinator）：**
- 無證據的非 ommd 同使用者行程：**維持不涵蓋**。理由：系統守護程序（systemd、sshd-session、ssh-agent 等）常駐且無路徑證據，涵蓋會讓清理永久停擺。殘餘風險：cwd 在 worktree 內又無任何路徑證據的非 ommd 行程；接受並記錄，由 pump 的 herdr pane 判定補足。
- 壓力模式（磁碟 ≥ DISK_CLEAN_PCT）是否忽略無證據 ommd：**不忽略**（維持 fail closed）。無證據的 ommd 由 coordinator 手動結束；磁碟告警（DISK-full ticket）已存在。
- park_wait HOLD 無上限：**不加上限**。停放 HOLD 本來就需人工裁決；既有通知與冷卻機制通知 coordinator，不另設自動逾時。
- wt_target_gc 的 covers 先於孤兒 ommd 例外：**維持 covers 優先**（fail closed）。讀不到 exe、PWD 在 target 內的孤兒 ommd 會 KEEP 到行程結束；殘留行程由 coordinator 清除。

**驗證：** test_proc_guard 10 OK、test_wt_sweommd、test_sandbox_gc、test_wt_target_gc、test_tmp_gc、test_park_wait OK；bash_lint、module_lint 1021、doc-refs 334 OK。POLICY auto、無衝突標記。已以 pr-open.sh 重推。

### Reply 2（coordinator 2026-12-24 23:30:15）

**裁決：**
1. **孤兒 ommd 與 wt_target_gc 順序：維持 covers 優先（fail closed）**，不改為以證據定位孤兒 ommd。理由：孤兒 ommd 的 exe 已讀不到，無法證明它不在用；定位不到就不刪。殘留行程由 coordinator 清除。wt_target_gc.py 檔頭已補記此順序。
2. **快照證據的殘餘風險：接受並記錄**，不改成「ommd 證據未排除即涵蓋」。理由：swe-ommd 常駐，那會讓所有 worktree 永久 KEEP。swe-ommd 的 worktree 另由 herdr pane cwd 保護（wt_sweommd 傳入），其餘 ommd 的殘餘風險寫入 proc_guard 檔頭與 lifecycle.md §7。

**修正：** 只有文件與檔頭註解，程式行為不變。bash_lint、module_lint 1021、doc-refs 334、test_proc_guard、test_wt_target_gc OK。POLICY auto、無衝突標記。已以 pr-open.sh 重推。

### Reply 3（coordinator 2026-12-25 00:29:04）

**修正：**
1. sandbox_gc.apply：刪除前重查改為 herdr pane list 重取（wt_sweommd.pane_cwd_map），傳入 unknown_procs(pane_cwds=…)，與規劃時的證據一致；herdr 失敗 → SKIP（fail closed）。測試 test_pane_evidence_kept_at_apply_recheck。
2. **裁決改變：** wt_target_gc 的孤兒 ommd 例外改為磁碟壓力（pressure）模式下生效：孤兒 ommd（ppid=1、無 pane）不再擋 target 回收，因為 GC-backport-target 的問題是永久擋住回收；刪除只移除建置產物，行程仍可由已開啟的 inode 執行。normal 模式與非孤兒 ommd 照舊 fail closed。Unknown 新增 ppid（/proc/<pid>/stat）。測試 test_orphan_unreadable_ommd_released_only_under_pressure；原 test_unreadable_ommd_keeps_only_its_worktree 改為非孤兒（ppid≠1）。

**驗證：** test_sandbox_gc（7）、test_wt_target_gc、test_proc_guard、test_wt_sweommd、test_tmp_gc、test_park_wait OK；bash_lint、module_lint 1021、doc-refs 334、pump-blocker 145 OK。POLICY auto、無衝突標記。已以 pr-open.sh 重推。

### Reply 4（coordinator 2026-12-25 01:56:49）

此次 FAIL 針對舊 head 4e08aa5a9，唯一項目是 scripts.md wt-cleanup 列寫了不存在的 CLI 子指令 `proc_guard.py evidence`。已改為實際子指令 `covers`，重推 head 82f960a2a。請以新 head 的 review 為準，不需要再改程式碼。

**Done（coordinator 2026-12-25 03:08:51）：** PR #796 已合併（gh 確認 MERGED）。/proc 讀不到連結的行程不視為閒置（D-187）已合併（82f960a2a，review PASS）。
