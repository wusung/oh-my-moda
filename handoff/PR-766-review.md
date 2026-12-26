**Task ID:** PR-766-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-249 的 PR #766（swe 分支 `D-249-swe-20262371`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** da7d1702ef4003fcb90c849270606c390cea3dbe
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-766/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-249 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-249-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-766/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-766/PR.part-01.diff | 1941／214 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-766/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-766/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `da7d1702ef4003fcb90c849270606c390cea3dbe`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-766-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** da7d1702ef4003fcb90c849270606c390cea3dbe
**Review：** PASS

摘要：兩份 diff 全部讀完，並對照 REQ-189 FR-189-13、18、21、26 與 AC-189-24、25、30、31，以及派工單 L1～L8 與修正輪 1。只讀碼，沒有執行測試；測試結果以 CI 為準。

損失與核准：`Tool::loss` 有值時才需要權限，`run` 與 `run_streaming` 都經同一個權限判定。移除前重算並與核准內容比對，不同就拒絕；prompt tool 以 `updatedInput` 改成捨棄變更時，也會因核准內容不符而拒絕。`--force` 只在有核准內容時帶一次。

變更判斷：`name` 與 `--worktree` 都以 `git worktree add -b` 新建，因此記錄的 `base` 是建立時的 commit，不會把既有 commit 誤判為沒有變更。git 失敗、含 submodule 或找不到原分支時視為有變更。

分支刪除：只刪 ommd 建立且 worktree 目前所在的分支，以 `update-ref -d` 比對檢查時的 commit。使用中（含 rebase、bisect）、已移動或 git 失敗時保留並說明。`update-ref` 在未受信任的 repo 仍套用停用 hooks 的覆寫，並已列入 `d114_git_matrix`。

既有測試的期待值改動都有條文依據。沒有無關改動、scripts／hooks 改動、備份檔或憑證；crates/ 外只有任務筆記與 usage.md。

不影響判定的觀察：（一）`-p` 搭配 `--permission-prompt-tool` 時，傳給該工具的內容只有參數，沒有會遺失的數量；條文沒有要求，可另案考慮。（二）重新檢查只比對檔案清單，不比對內容，usage.md 已寫明。（三）以 `setsid` 脫離的背景命令偵測不到，PR 與 usage.md 已寫明。
