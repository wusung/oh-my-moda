**Task ID:** PR-711-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #711（分支 `pr/tmp-gc`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 078bbc7a47cb9a5735814c5892b9ccc87d068efe
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-711/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-711/PR.diff | 493／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-711/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-711/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-711/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `078bbc7a47cb9a5735814c5892b9ccc87d068efe`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-711-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 078bbc7a47cb9a5735814c5892b9ccc87d068efe
**Review：** FAIL
- scripts/py/tmp_gc.py｜實作缺陷｜（上一輪已退回，本 head 未修）judge() 只以前綴 `ommd-` 認定測試殘留，會命中產品的 scratchpad 根目錄 `/tmp/ommd-<uid>`（crates/oh-my-moda-agent/src/scratchpad.rs tree_root()；所有 session 共用，結構 `<專案>/<session-id>/scratchpad`，另含沙箱 TMPDIR 用的 `tmp`）。newest_mtime 只看該目錄與直接子項，在既有 session 的 scratchpad 內寫檔不會更新這兩層 mtime；檔案寫完即關、行程 cwd 在專案目錄時，proc_refs 也看不到。情境：連續 6 小時沒有新專案或新 session 目錄建立，且沒有行程以樹內路徑為 cwd／exe／開啟檔案 → 整棵樹被 rmtree，執行中 session 的暫存檔一併消失，並繞過產品的保留期清理。handoff/TMP-tmpfs-memory-coordinator.md 的 pm 補充已寫明此目錄「不可整個刪除」。同類風險：src/tool/output_limit/store.rs ToolResults::private() 的 `/tmp/ommd-<uuid>/tool-results`（不保存的 session 與子代理使用中）。修正：排除 `^ommd-[0-9]+$`；`ommd-<uuid>` 同樣排除或確認沒有存活的 ommd 行程才刪（或整體改用測試前綴允許清單）；補「`ommd-<uid>` 深層剛寫入、上兩層 mtime 舊、無 refs → 保留」的測試。
- scripts/py/tmp_gc.py｜實作缺陷｜（上一輪已退回，本 head 未修）run() 每 REFRESH 項重掃 /proc 時，refs_fn 回 None 會沿用舊的 tops 繼續刪，與檔頭「/proc 掃描失敗 → 拒絕刪除」不符；觸發重掃的那一項在重掃前已判定為 DEL，重掃後沒有重判就刪除，即使新結果顯示它正在使用。修正：重掃失敗即停止刪除並記 fail；重掃成功後對當前項重新 judge()；補測試。
- scripts/py/tmp_gc.py｜需求待釐清｜（上一輪已提出，本 head 未處理）檔頭寫大檔「不刪」、roles.md 寫 /tmp 內閒置 > 100MB 的檔案「只通知 coordinator」，但第一層名稱為 `ommd-*` 的大檔或 `ommd-*` 目錄內的大檔，閒置滿 6 小時且無行程使用時會先被刪除迴圈刪掉（big_files 在迴圈之後才執行）。要保護就在 DEL 前排除含大檔的項目；要刪就在檔頭與 roles.md、automation.md、scripts.md 寫明此例外。

本輪依 PR.diff 核對，上一輪退回（head 7a6354df35a56b5b92a64229afa04c0622d77bb4，handoff/PR-711-review-fail-coordinator.md）的 3 項在目前 head 都仍存在，該退回單的 Reply 也沒有處理紀錄。

其餘部分只讀碼、未執行測試：mem_gate 的 /tmp 警告只寫 stderr，swe-fix-start.sh 以 $(…) 只取 stdout，判定與 exit code 不變；pr_gc.py 的 TSV 欄位與 pump.sh 的 read／push 相符；test_pr_gc.py 以 TMP_GC_ROOT 隔離真實 /tmp；reference 三檔已同步更新；未見繞過防護、憑證外洩或備份暫存檔。
