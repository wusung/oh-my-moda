**Task ID:** PR-773-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #773（分支 `pr/pump-perf-2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 56ad2166036c42ebd8375d297622b22fd8400cc7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-773/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-773/PR.diff | 881／18 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-773/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-773/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-773/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `56ad2166036c42ebd8375d297622b22fd8400cc7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-773-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 56ad2166036c42ebd8375d297622b22fd8400cc7
**Review：** PASS

摘要：已讀完整份 PR.diff，並對照主 tree 的 lib-roles.sh、lib-release.sh、release.sh、blocker_worked.py、blocker_backport.py、blocker_taskpr.py、close_marker.py 與 pr_lib.py、swe_facts.py 相關函式。以下為讀碼結論；本 tab 只讀，未執行測試，也未查 CI 結果。

規則 3e：created 與 blk_created 的 git 指令、取較早者、回 0 的條件相同；scan 的 W／B／T 直接呼叫原模組函式，G 以較寬的 regex 篩候選後用原 git log 確認，M 用同一個 BASE_RE。批次沒有輸出的單，lib-roles.sh 以「陣列未設才展開」退回逐張呼叫。

規則 1／1e：cuts 只預填判定有效的切點紀錄，其餘仍由 cut_record 判定；merges 的三個條件與 main_merge 相同，不合格的 sha 回空值並照舊列入 BADSHA，批次失敗則逐一呼叫 main_merge；cut 的候選順序與同數取先者和原 release_cut 相同。

未發現繞過防護、憑證外洩、無關改動或備份檔；automation.md 與 scripts.md 已同步。

不影響判定的觀察：(1) closed_marker 直接 decode，沒有 sys.stdin 的換行轉換，只有單獨的 CR（非 CRLF）當行分隔時 M 欄才可能與原管線不同，實際交接單不會這樣寫。(2) release_facts.py 的 bash_cut_main 用 lib-roles.sh 內的 ROOT、不用 --root；正式呼叫兩者相同，只有測試的暫存 repo 會不同，而 test_cut_equal_ref_release_cut 中另有同 commit 的有效紀錄，所以沒有測到這條退路。(3) release_cut 改為單一 Python 呼叫、沒有 bash 退路，程式失敗時回空值，pump.sh 會改用 main 的根 commit 當切點。
