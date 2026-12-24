**Task ID:** PR-792-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #792（分支 `pr/swe-ommd-reload-v2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 667a9ef64bfdc50abe8d1327157d523ab6da153d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-792/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-792/PR.diff | 445／21 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-792/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-792/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-792/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `667a9ef64bfdc50abe8d1327157d523ab6da153d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-792-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 667a9ef64bfdc50abe8d1327157d523ab6da153d
**Review：** FAIL
- .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜本 PR 新增 scripts/py/swe_ommd_quiesce.py（換版前讓 ommd 閒置的新腳本，reload 一行呼叫），但 scripts.md 的腳本索引沒有該檔列；repo 慣例每支 scripts/py 腳本有一列（用途、呼叫者、測試、輸出），reload 列只提到 reload 本身。依檢查項「流程改動未同步更新 reference 檔」判為缺陷，補一列即可。
- scripts/py/swe_ommd_quiesce.py｜需求待釐清｜quiesce 在進入時狀態為 blocked（核准詢問或選單）也會先送一次 ctrl+c（`if st not in ("none", "idle")` 未排除 blocked）。Ctrl+C 會取消該詢問，之後若回到 idle 就送 /exit。commit 與 reference 只寫「工作中只送一次 Ctrl+C」、「核准詢問不送」，未規定進入時已是詢問的情況。舊版 reload 也對非 idle 送 ctrl+c，屬既有行為；請裁決：進入時 blocked 是否仍送 ctrl+c，或改為不送、記失敗。

其餘判讀：ommd_screen.py draft 用到的輔助函式皆已定義；swe_facts.py 的 Ctx（coord／handoff）存在；swe-ommd-start.sh 寫入的 task= 值（工作樹目錄名，如 SA-206-swe-ommd）與 session_task 的比對一致；測試所用的 rc3 畫面 fixture 皆在 repo；reload 的 mismatch 分支與 fail 計數沿用既有變數。本次未執行測試（唯讀權限，無法執行 Python／shell），判定以讀程式碼為準。
