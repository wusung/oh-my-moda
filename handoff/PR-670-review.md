**Task ID:** PR-670-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #670（分支 `pr/regress-order`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d5e838440f1836a5f0d6beff428ff3a5b7de4bc4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-670/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-670/PR.diff | 561／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-670/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-670/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-670/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d5e838440f1836a5f0d6beff428ff3a5b7de4bc4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-670-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d5e838440f1836a5f0d6beff428ff3a5b7de4bc4
**Review：** FAIL

- scripts/regress-acceptance.sh｜實作缺陷｜停止時 HOME-GUARD 命中（exit 86）會被吞掉，與註解「HOME-GUARD 命中時照常寫報告與 triage 單（不吞掉命中）」及 scripts.md 所述不符。guard 是在 `out=$(cd "$SB" && "${HG[@]}" …)` 的命令替換子 shell 裡執行；子 shell 與主腳本同行程群組，且 bash 在子 shell 會把 `trap 'STOPSIG=…'` 重設為預設動作，所以 `killpg` 的 SIGTERM 直接終止子 shell。主腳本仍會讀 pipe 到 guard 結束（guard 的比對與清理不受影響），但 `rc=$?` 取到的是子 shell 的 143，不是 guard 的 86 → `HGSTOP` 維持空字串 → `[ -z "$HGSTOP" ] && stopped` 直接 exit 0，不寫報告與 triage 單，`$out` 內的 FAIL 行也丟棄，只剩 guard 寫的 patrol.log。base_fails 的 `out=$(cd "$bsb" && … "${HG[@]}" …)` 後的 `[ $? = 86 ]` 同樣失效。建議：子 shell 內以 `exec` 啟動 guard（`cd "$SB" && exec "${HG[@]}" …`，base_fails 改用 `exec env PATH=…`），讓收訊號與回傳 exit code 的是 guard 本身。
- scripts/tests/test_regress_ctl.py｜實作缺陷｜實際指令鏈測試測不到上一項：`real_chain()` 的假主腳本把 `HGSTOP=""` 寫死、沒有依 rc 設定，唯一的 `A rc=143` 斷言在「子 shell 被 SIGTERM 終止」與「guard 回 128＋15」兩種情況下都成立；test_regress_home_guard.py 的 `test_claude_hit_still_86_when_stopped` 只對 guard 單獨送訊號，沒有經過命令替換與群組訊號。請補：經 `killpg` 停止且 guard 命中（exit 86）時，主腳本取得 86、設定 HGSTOP 並走寫報告的路徑。

摘要：以讀碼判定，沒有執行測試或重現。前次退回的主要問題（訊號送不到 timeout 群組、guard 不比對不清理、續跑下一支）在此 head 已有對應修正；排序、暫緩、同線較新 rc 判斷、pid 核對與 reference 兩檔同步未發現其他問題。checks.md 列的疑似憑證（test_regress_home_guard.py:197）不在本 PR 新增的行內。

版本說明：本單審的是 d5e838440；分支 pr/regress-order 已於 2026-12-24 01:23 推到 7b5e69d2ddef4d03cfaa637d6251e27f7f8dadda（coordinator 記錄為合入含 #677 的 main 並調整測試），該 head 的內容不在審查資料中，本判定不涵蓋。main 現行的 guard 在假 HOME 下只記 NOTE、不還原也不回 86，此 head 的新測試仍以舊行為斷言，請以新 head 確認。修正前先核對上述兩項在新 head 是否仍存在。
