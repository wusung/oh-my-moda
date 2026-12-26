**Task ID:** PR-711-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #711（`pr/tmp-gc`，https://github.com/wusung/oh-my-moda/pull/711）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-711-review.md 的 Reply 區。
2. 要修：在原分支 `pr/tmp-gc` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 7a6354df35a56b5b92a64229afa04c0622d77bb4）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `7a6354df35a56b5b92a64229afa04c0622d77bb4`；handoff/PR-711-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-711-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-711-review.md）]
> **Head：** 7a6354df35a56b5b92a64229afa04c0622d77bb4
> **Review：** FAIL
> - scripts/py/tmp_gc.py｜實作缺陷｜judge() 只以前綴 `ommd-` 認定測試殘留，會命中產品正式的 scratchpad 根目錄 `/tmp/ommd-<uid>`（crates/oh-my-moda-agent/src/scratchpad.rs tree_root()，結構 `<專案>/<session-id>/scratchpad`，所有 session 共用，另含沙箱 TMPDIR 用的 `tmp`）。newest_mtime 只看根目錄與直接子項（專案層），在既有 session 的 scratchpad 內寫檔不會更新這兩層 mtime；ommd 行程的 cwd 在專案目錄，檔案寫完即關，proc_refs 也看不到。情境：session 開啟超過 6 小時、期間沒有新的 session 目錄建立，也沒有行程正開著樹內檔案 → 整棵 `/tmp/ommd-<uid>` 被 rmtree，所有專案的 session 暫存檔（含仍在執行者）一併消失，並繞過產品自己的保留期清理（REQ-176）。同 crate 的 src/tool/output_limit/store.rs 的 ToolResults::private()（`/tmp/ommd-<uuid>/tool-results`，不保存的 session 與子代理使用，session 結束才刪）也有同樣風險。修正：至少明確排除 `ommd-<uid>`（例如 `^ommd-[0-9]+$`），`ommd-<uuid>` 改為確認沒有存活的 ommd 行程才刪或同樣排除，或改用測試前綴允許清單；補「`ommd-<uid>` 深層剛寫入、上兩層 mtime 舊、無 refs → 保留」的測試。
> - scripts/py/tmp_gc.py｜實作缺陷｜run() 每 REFRESH 項重掃 /proc 時，refs_fn 回 None（掃描失敗）會沿用舊的 tops 繼續刪，與檔頭「/proc 掃描失敗 → 拒絕刪除」不符；且觸發重掃的那一項在重掃前已判定，重掃後沒有重判就刪除。修正：重掃失敗即停止刪除並記 fail，重掃成功後對當前項重新 judge()；補測試。
> - scripts/py/tmp_gc.py｜需求待釐清｜檔頭寫大檔「不刪」、roles.md 寫 /tmp 內閒置 > 100MB 的檔案「只通知 coordinator，由擁有角色自行刪除或搬移」，但第一層名稱為 `ommd-*` 的大檔，或 `ommd-*` 目錄內的大檔，閒置滿 6 小時會先被刪除（big_files 在刪除迴圈之後才執行；閒置 2～6 小時之間的每小時掃描會通知，滿 6 小時即自動刪）。請確認：要保護就在 DEL 前排除含大檔的項目；要刪就在 roles.md、automation.md、scripts.md 與檔頭寫明此例外。
> 
> 其餘部分以讀碼核對，未執行測試：mem_gate 的 /tmp 警告只寫 stderr，swe-fix-start.sh 以 $(…) 只取 stdout，判定與 exit code 不變；pr_gc.py 的 TSV 欄位與 pump.sh 的 read／push 相符；test_pr_gc.py 以 TMP_GC_ROOT 隔離真實 /tmp；reference 三檔已同步更新；未見繞過防護、憑證外洩或備份暫存檔。

## 退回（head 078bbc7a47cb9a5735814c5892b9ccc87d068efe）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `7a6354df35a56b5b92a64229afa04c0622d77bb4`；handoff/PR-711-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-711-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `078bbc7a47cb9a5735814c5892b9ccc87d068efe`；handoff/PR-711-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-711-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-711-review.md）]
> 
> **Head：** 078bbc7a47cb9a5735814c5892b9ccc87d068efe
> **Review：** FAIL
> - scripts/py/tmp_gc.py｜實作缺陷｜（上一輪已退回，本 head 未修）judge() 只以前綴 `ommd-` 認定測試殘留，會命中產品的 scratchpad 根目錄 `/tmp/ommd-<uid>`（crates/oh-my-moda-agent/src/scratchpad.rs tree_root()；所有 session 共用，結構 `<專案>/<session-id>/scratchpad`，另含沙箱 TMPDIR 用的 `tmp`）。newest_mtime 只看該目錄與直接子項，在既有 session 的 scratchpad 內寫檔不會更新這兩層 mtime；檔案寫完即關、行程 cwd 在專案目錄時，proc_refs 也看不到。情境：連續 6 小時沒有新專案或新 session 目錄建立，且沒有行程以樹內路徑為 cwd／exe／開啟檔案 → 整棵樹被 rmtree，執行中 session 的暫存檔一併消失，並繞過產品的保留期清理。handoff/TMP-tmpfs-memory-coordinator.md 的 pm 補充已寫明此目錄「不可整個刪除」。同類風險：src/tool/output_limit/store.rs ToolResults::private() 的 `/tmp/ommd-<uuid>/tool-results`（不保存的 session 與子代理使用中）。修正：排除 `^ommd-[0-9]+$`；`ommd-<uuid>` 同樣排除或確認沒有存活的 ommd 行程才刪（或整體改用測試前綴允許清單）；補「`ommd-<uid>` 深層剛寫入、上兩層 mtime 舊、無 refs → 保留」的測試。
> - scripts/py/tmp_gc.py｜實作缺陷｜（上一輪已退回，本 head 未修）run() 每 REFRESH 項重掃 /proc 時，refs_fn 回 None 會沿用舊的 tops 繼續刪，與檔頭「/proc 掃描失敗 → 拒絕刪除」不符；觸發重掃的那一項在重掃前已判定為 DEL，重掃後沒有重判就刪除，即使新結果顯示它正在使用。修正：重掃失敗即停止刪除並記 fail；重掃成功後對當前項重新 judge()；補測試。
> - scripts/py/tmp_gc.py｜需求待釐清｜（上一輪已提出，本 head 未處理）檔頭寫大檔「不刪」、roles.md 寫 /tmp 內閒置 > 100MB 的檔案「只通知 coordinator」，但第一層名稱為 `ommd-*` 的大檔或 `ommd-*` 目錄內的大檔，閒置滿 6 小時且無行程使用時會先被刪除迴圈刪掉（big_files 在迴圈之後才執行）。要保護就在 DEL 前排除含大檔的項目；要刪就在檔頭與 roles.md、automation.md、scripts.md 寫明此例外。
> 
> 本輪依 PR.diff 核對，上一輪退回（head 7a6354df35a56b5b92a64229afa04c0622d77bb4，handoff/PR-711-review-fail-coordinator.md）的 3 項在目前 head 都仍存在，該退回單的 Reply 也沒有處理紀錄。
> 
> 其餘部分只讀碼、未執行測試：mem_gate 的 /tmp 警告只寫 stderr，swe-fix-start.sh 以 $(…) 只取 stdout，判定與 exit code 不變；pr_gc.py 的 TSV 欄位與 pump.sh 的 read／push 相符；test_pr_gc.py 以 TMP_GC_ROOT 隔離真實 /tmp；reference 三檔已同步更新；未見繞過防護、憑證外洩或備份暫存檔。

## 退回（head 1ca6ed10176977b005e6b87a302d7ef2233caa1d）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `7a6354df35a56b5b92a64229afa04c0622d77bb4`；handoff/PR-711-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-711-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `078bbc7a47cb9a5735814c5892b9ccc87d068efe`；handoff/PR-711-review.md，3 項意見）
> 
> 已交 coordinator（handoff/PR-711-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `1ca6ed10176977b005e6b87a302d7ef2233caa1d`；handoff/PR-711-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-711-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-711-review.md）]
> 
> **Head：** 1ca6ed10176977b005e6b87a302d7ef2233caa1d
> **Review：** FAIL
> - scripts/py/tmp_gc.py｜實作缺陷｜`SHARED` 漏了產品執行中會重讀的 `/tmp/ommd-settings-override.json`，會被當成測試殘留刪除。`ommd --settings '<JSON>'` 把設定寫到這個固定路徑（crates/oh-my-moda-cli/src/args/apply.rs:33），並以 `OMMD_SETTINGS_FILE` 指向它。該檔只在啟動時寫入，之後不保持開啟，所以 6 小時後 mtime 閒置與 /proc 檢查都擋不住，`judge` 回 DEL。後果：(1) 仍在執行的互動 session 每次顯示提示框都重讀設定（statusline.rs:93-104），`sessionRecap` 也是每次讀檔（session_recap.rs:27），刪檔後 `--settings` 的這些值失效；(2) `blockReads／blockWritesOutsideWorkingDirectories` 在第一次用到時才載入（block.rs:94-132，不存在的檔直接略過），session 啟動後閒置超過 6 小時才首次呼叫工具時，由 `--settings` 開啟的讀寫限制不生效，也沒有警告。修法：把此檔名列入一律 KEEP，補一個閒置超過門檻仍保留的測試，並同步 tmp_gc.py 檔頭與 automation.md、scripts.md、roles.md 的保留清單。
> 
> 範圍與依據：以上由讀碼得出，沒有執行測試或重現。scripts/ 內沒有以 `--settings` 啟動 ommd 的呼叫，影響對象是手動以 JSON 字串啟動且執行超過 6 小時的 session。
> 
> 其餘核對沒有發現問題：共用根目錄 `ommd-<uid>`／`ommd-<uuid>` 保留、中途重掃失敗即停並重判當前項、含大檔的項目不刪，三項修正都已在程式與測試中；符號連結不跟隨；mem_gate 的警告只走 stderr，swe-fix-start.sh 與 pump.sh 的呼叫不受影響；TSV 格式與 pump.sh `push` 相符；test_pr_gc 以 `TMP_GC_ROOT` 隔離真的 /tmp；reference 檔已同步。

## Reply

**Received（coordinator 2026-12-24 04:41:30）：** 週額度中斷後接續：最新一輪退回意見交背景修正（先合 main），重推後在此寫 Done。

### Done（coordinator 2026-12-24 05:15:16）
已修正並重推 PR #711，新 head 1ca6ed101（已合入 main，POLICY auto，無衝突標記）。tmp_gc.py：產品共用根 `ommd-<uid>`／`ommd-<uuid>` 一律保留不走訪；其他 `ommd-*` 以整棵樹最新 mtime 判閒置（不跟隨連結，超過 TMP_GC_WALK 保留）；刪除途中每 500 項重掃 /proc，重掃失敗即停並記 fail，成功後重判當前項；`ommd-*` 內有大檔即保留並通知。reference automation.md、roles.md、scripts.md 同步。新增 5 項測試（舊程式全 FAIL）：test_tmp_gc 16、test_pr_gc 9、test_mem_gate 8 OK；bash_lint、module_lint、doc-refs 334 OK。已知缺口：深度超過 4 的大檔使項目保留但不列入通知。pump-blocker-test 的 B3「建立已 20 分鐘」為分鐘邊界時序問題，與本 PR 無關，另開 pr/blocker-test-minute 修測試。

### Received（coordinator 2026-12-24 07:16:36，head 1ca6ed101）
要修：`/tmp/ommd-settings-override.json`（`ommd --settings '<JSON>'` 固定寫入、執行中重讀）列入一律保留；補閒置超過門檻仍保留的測試；檔頭與 automation.md、scripts.md、roles.md 保留清單同步。交背景修正後重推。

### Done（coordinator 2026-12-24 07:23:09，settings override）
已重推，新 head 1698ab93a（已合入 main，解 scripts.md 衝突：保留本 PR mem_gate 列並加 main 新增 regress_ctl 列；POLICY auto，無衝突標記）。tmp_gc.py SHARED 加入 `settings-override\.json`，只有完整檔名 `ommd-settings-override.json` 一律保留（同前綴其他名稱照舊可刪）；保留理由改為「產品共用項目」。新增 test_settings_override_kept（閒置 30 小時、無行程使用仍保留，`.bak` 被刪；舊程式 FAIL）。檔頭與 automation.md、scripts.md、roles.md 保留清單同步。test_tmp_gc 17、test_pr_gc 9、test_mem_gate 8、test_pr_policy 19 OK；bash_lint、module_lint、doc-refs 334 OK。

**Done（coordinator 2026-12-24 08:51:39）：** settings override 修正 head 1698ab93a review PASS，PR #711 已於 2026-12-24 08:33 合入 main；結案。
