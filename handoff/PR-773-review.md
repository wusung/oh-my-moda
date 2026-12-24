**Task ID:** PR-773-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #773（分支 `pr/pump-perf-2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d0b66f1feae586ceb819cf51d88f2004357d603b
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
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d0b66f1feae586ceb819cf51d88f2004357d603b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-773-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d0b66f1feae586ceb819cf51d88f2004357d603b
**Review：** PASS

摘要：靜態審查，PR.diff 全部讀完，並對照 main 上的 lib-roles.sh、lib-release.sh、release.sh、blocker_worked／backport／taskpr.py、close_marker.py、pr_lib.py、bash_lint.py；本 tab 只讀，未執行任何測試。

規則 3e：blocker_facts.py 的 created 與 W／G／B／T／M 各欄與原逐張檢查同義；G 欄的批次 regex 只用來排除，有候選仍跑原本那條 git log 確認。陣列以「ID、交接單、建立 epoch」為鍵，查不到（含 Python 失敗、沒有輸出）時走原本的逐張呼叫；blk_closed 其餘判定與順序未動。

規則 1／1e：release_facts.py 的 cuts 只預填判定有效的紀錄，其餘仍由 cut_record 判定；merges 查不到的 sha 仍呼叫 main_merge，不合格者照舊列入 BADSHA；cut 保留候選順序與「嚴格最大、同數取先」。祖先判定的批次 rev-list 失敗時改為逐一 merge-base。

其他：reference 的 automation.md、scripts.md 已同步；未見繞過防護、憑證外洩、無關改動或備份檔。test_close_marker.py 的斷言改動與 lib-roles.sh 新寫法相符，且原管線仍保留為退路。

不擋合併的觀察：release_facts.py 的 bash_cut_main 沒有使用 --root，而是用 lib-roles.sh 內寫死的 ROOT；正式呼叫時兩者相同，不影響結果。但 test_release_facts.py 的暫存 repo 不會套用到這條退路，且 v0.15.0（非 ASCII）與有效的 v0.4.0 指向同一個 commit，該測試驗不出這條退路的錯誤。日後改到此檔時可順帶補上。
