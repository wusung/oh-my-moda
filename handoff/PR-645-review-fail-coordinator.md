**Task ID:** PR-645-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #645（`pr/release-empty-rc`，https://github.com/wusung/oh-my-moda/pull/645）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-645-review.md 的 Reply 區。
2. 要修：在原分支 `pr/release-empty-rc` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head d2860318fa96c9b551ba137e38f4731d95d97367）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `d2860318fa96c9b551ba137e38f4731d95d97367`；handoff/PR-645-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-645-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-645-review.md）]
> **Head：** d2860318fa96c9b551ba137e38f4731d95d97367
> **Review：** FAIL
> - scripts/py/rc_same_tree.py｜實作缺陷｜absorb() 把這輪合併的承載 commit 一律改記為「基底 rc commit」（`out[c] = a.base if car in fresh else car`），但合併清單第二欄在 release.sh 是 revert 的對象：line_state 遇到「main 已 revert」或「計畫排除」時以 `REVS+=("${CAR[$c]} …")` 取承載，apply_items 對它執行 `git revert [-m 1] <承載>`，並從 NEWM 移除所有承載等於它的項目。基底 rc commit 是該 rc 最後套用的那一項，常與被記入的合併無關，結果會靜默 revert 掉別的修正，真正要拿掉的內容仍留在本線。以本 PR 的 ER 段為例：rc.2 依序合併 ZT-905、ZT-907 兩個 backport，頂端是 ZT-907 的合併；ZT-905 的 forward-merge（m5）被記為承載＝rc.2。之後 main revert m5，下一個 rc 會執行 `git revert -m 1 <rc.2>`，拿掉 ZT-907、留下 ZT-905，且沒有衝突或錯誤。sha 鍵 backport 記入後再以計畫排除該任務，路徑相同。修正方向：承載記為基底歷史中真正帶入該內容的 commit；找不到時用明確標記，讓 line_state／apply_items 對這種項目 FAIL 交 triage（或要求 backport 取代），不可拿基底 commit 去 revert。請補 e2e：記入後在 main revert 該合併（以及計畫排除該任務），斷言其他修正仍在、不會靜默出錯誤內容的 rc。
> - scripts/release.sh｜需求待釐清｜內容相同時只改寫基底 rc 的合併清單，不更新 docs/releases/v<rc>.md 的「- 任務：」。該欄在正常出版時只列合併已進清單的任務（listed），而 promote_check 以 `rc_field "v$SV" 任務` 作為 promote_gate.py 的 --ids。若本線任務的合併在基底 rc 時尚未進清單、這次才被記為已含，它不會出現在該欄，正式版的任務判定檢查也就不會涵蓋它（原本由新 rc 的報告列出）。請確認是否要補記任務，或由 promote_check 另行納入。
> 
> 審查方式：讀完 PR.diff 全部內容，並對照 main 上的 scripts/release.sh（line_state、apply_items、release_line、promote_check）與 scripts/lib-release.sh（tag_manifest、_replay）靜態推演；沒有執行測試，上述 revert 情境未實跑。
> 
> 其餘核對沒有發現問題：tree 比對失敗或出錯時照常出 rc；凍結線 rc.1 重試不適用；release_hot.py 的結案標記、歸線與時間判斷和文件一致；每條線開跑前重讀計畫後重新推導版號線，dry-check 不受影響；reference 兩檔已同步更新；未見繞過防護、憑證外洩或備份暫存檔。

## 退回（head 7ecbd43a6c2d2b02f86590663de651eb94f16edf）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `d2860318fa96c9b551ba137e38f4731d95d97367`；handoff/PR-645-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-645-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `7ecbd43a6c2d2b02f86590663de651eb94f16edf`；handoff/PR-645-review.md，2 項意見）
> 
> 已交 coordinator（handoff/PR-645-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-645-review.md）]
> 
> **Head：** 7ecbd43a6c2d2b02f86590663de651eb94f16edf
> **Review：** FAIL
> - scripts/release.sh｜實作缺陷｜承載為 `same-tree:<基底>` 的項目需要 revert 時，正式版檢查會漏擋。line_state 尾端的 REVS 排序只保留 `git rev-list "$BASE"` 裡有的 commit（`($1 in o)`），`same-tree:…` 不是 commit，整列被濾掉；本 PR 只在濾掉前以 norevert 寫進 BPERR。promote_check 判斷「最新 rc 含計畫排除的任務／main 已 revert 的合併」只看 `${#REVS[@]}`，不看 BPERR，因此 REVS 為空時不再回 WAIT。情境：sha 鍵無差異 backport 記入 rc.3（承載 same-tree）→ PM 計畫排除該任務或 main revert 該合併 → 出版 FAIL、沒有新 rc，但 rc.3 若已部署、回歸沒有新失敗、任務皆已判定，推進器規則 1b 的 `release.sh --promote` 仍會把 rc.3 打成正式版，內含應拿掉的內容。出版 FAIL 與 triage 單都不擋 --promote。改動前的承載一律是真 commit，同情境會 WAIT，屬本 PR 新增的退步。修正方向：promote_check 對承載不明而需 revert 的項目同樣回 WAIT（例如 line_state 另記這些項目供 promote_check 判斷；不要直接以整個 BPERR 判斷，以免無關的 backport 不合規也擋正式版）。請在 ER「承載不明」段補 `--promote-check` 斷言（計畫排除、main revert 各一）；現有 ER 段只驗 --plan-picks 與出版 FAIL。
> - scripts/py/rc_same_tree.py｜需求待釐清｜norevert 指示執行 `backport-register.sh <main 合併 sha12> <版號>`，但承載不明的主要來源正是同一個 sha 鍵的無差異 backport，分支 `<sha12>-backport-v<版號>` 若還在，backport-register.sh 會以「分支已存在（要重做請先由 lead 刪除該分支與 worktree）」拒絕。請確認是否在訊息與 release.md 補上「先由 lead 刪除舊分支與 worktree」，並以 e2e 走完「承載不明 → backport 取代 → 恢復出版」；目前測試停在 FAIL，沒有驗證復原路徑。
> 
> 審查方式：讀完 PR.diff 全部內容，對照 main 上的 scripts/release.sh、lib-release.sh、pump.sh、backport-register.sh、py/promote_gate.py、py/promote_carry.py、py/backport_cover.py 靜態推演；沒有執行測試，上述情境未實跑。
> 
> 上一輪兩項的處理：承載改以 patch-id 在基底第一父鏈找唯一且未被 revert 的 commit，找不到就標記，不再拿基底 rc commit 去 revert，原缺陷的 revert 路徑已修正；任務補進基底 rc 報告「- 任務：」並 commit，promote_gate 的 --ids 會涵蓋。第一項的標記做法帶出上面的 promote_check 漏擋。
> 
> 其餘核對沒有發現問題：tree 不同或 absorb 出錯時照常出 rc；凍結線 rc.1 重試不適用；release_hot.py 的結案標記、歸線與時間判斷和文件一致；每條線開跑前重讀計畫，dry-check 不受影響；reference 兩檔已同步更新；未見憑證外洩、備份暫存檔或改動 hooks／權限設定。

## Reply

**Received（coordinator 2026-12-23 16:42）：** 兩項都修，不關 PR；已交背景在 `pr/release-empty-rc` 修正後重推。
- **實作缺陷：** 承載改記為基底歷史中真正帶入該內容的 commit；找不到時寫明確標記，line_state／apply_items 遇到這個標記又需要 revert 時 FAIL 交 triage（改用 backport），不拿基底 rc commit 去 revert。補 e2e：記入後 main revert 該合併、計畫排除該任務兩種情境，斷言其他修正仍在。
- **需求釐清（coordinator 裁決：補記任務）：** 內容相同、只改寫基底 rc 合併清單時，同步把這次記為已含、屬本線的任務 ID 補進 docs/releases/v<rc>.md 的「- 任務：」欄，讓 promote_check 的正式版判定涵蓋這些任務。理由：它們是本線任務，歸本線正確；不必另開一條 promote_check 的輸入路徑。與 #705 的「- 回移任務：」列格式相容。

**Done（coordinator 2026-12-23）：** 已重推，新 head 7ecbd43a6，POLICY auto，交 review 重審。
- 實作缺陷：rc_same_tree.py absorb 改在「切點..基底 rc」第一父鏈找 patch-id 與該 main 合併相同、未被 revert、唯一的 commit 當承載；找不到或不唯一記 `same-tree:<基底>`。新增 `rc_same_tree.py norevert`，release.sh line_state 對需要 revert 的 same-tree 項目列 BPERR、出版 FAIL 交 triage（指示改用 backport-register.sh），不拿基底 commit revert。
- 補記任務：absorb 把記入且屬本線的任務 ID 補進 docs/releases/<基底rc>.md 的「- 任務：」並加說明行，由 release.sh 一併 commit；與 #705「- 回移任務：」相容。release.md、scripts.md 同 commit 更新。
- 測試：test_rc_same_tree 10 項 OK、test_release_hot／test_backport_cover OK、bash_lint OK 4、module_lint OK、doc-refs E2E PASS 334、release-e2e ER 段 E2E PASS 42（新增 main revert、計畫排除、承載不明三情境斷言）。release-e2e 全套最後一次在修正措辭前跑，FAIL 2/526（F3 措辭已改回；SAFE porcelain 為執行中改工作樹所致），修正後未重跑全套，交 CI 判定。

**Received（coordinator 2026-12-23 22:28:09，第 2 輪，head 7ecbd43a6）：** 兩項都修，不關 PR；已交背景修正後重推。
- 實作缺陷：line_state 另記「承載不明而需 revert」的項目（不以整個 BPERR 判斷），promote_check 對它們回 WAIT；ER 段補計畫排除、main revert 各一的 --promote-check 斷言。
- 需求釐清（coordinator 裁決：補）：norevert 訊息與 release.md 寫明舊的 backport 分支仍在時，先由 lead 刪除舊分支與 worktree，再執行 backport-register.sh <main 合併 sha12> <版號>；e2e 走完「承載不明 → FAIL → 刪舊分支 → backport 取代 → 恢復出版、promote-check 不再 WAIT」。

**Done（coordinator 2026-12-23，第 2 輪）：** 已重推，新 head b835ba8cc，POLICY auto，交 review 重審。先合入 origin/main（無衝突）。
- 正式版漏擋：line_state 另記 NOREVS（`rc_same_tree.py unknown` 挑出承載為 same-tree:、backport 取代後仍須 revert 的項目，不以整個 BPERR 判斷）；promote_check 以 `rc_same_tree.py revs-wait` 組 WAIT，原有「含計畫排除的任務」「含 main 已 revert 的合併」措辭不變，新增「承載不明、須以 backport 取代 revert 的合併（<TaskID> <sha12>…；backport-register.sh <sha12> <版號>）」。
- 需求釐清：norevert 訊息與 release.md 寫明舊的 `<sha12>|<TaskID>-backport-v<版號>` 分支仍在時，先由 lead 刪除舊分支與 worktree 再登記；並註明此類舊分支已記為含在基底 rc，不受「封存後的 backport 分支不得刪除」限制。scripts.md 同步。
- 測試：test_rc_same_tree 11 項 OK（unknown／revs-wait、措辭斷言）、test_release* 42、test_backport* 9、test_promote* 47 OK；release-e2e ER 段 E2E PASS 51（計畫排除、main revert 各一 --promote-check WAIT；完整復原路徑：舊分支拒登 → 刪舊分支與 worktree → 重新登記並封存 → 新 rc 不含被排除內容、promote-check 不再為它 WAIT）；bash_lint OK 5、module_lint OK、doc-refs E2E PASS 334。release-e2e 全套未在本機跑（超過 30 分鐘），交 CI。
