**Task ID:** PR-870-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #870（分支 `pr/ommd-live-2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 6179af3ead45f3e2045b3e383ff7fb220398ec93
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/PR.diff | 495／35 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `6179af3ead45f3e2045b3e383ff7fb220398ec93`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-870-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 6179af3ead45f3e2045b3e383ff7fb220398ec93
**Review：** FAIL
- scripts/swe-ommd-reload.sh｜實作缺陷｜正式任務已開 task PR 時換版誤判為 mismatch、不提示繼續原任務：session task 為 <TaskID>-swe-<n>，且存在 handoff/<TaskID>-swe-<n>-merge-platform.md（已開 task PR）時，swe_facts 輸出 id=<TaskID>-swe-<n>；第 479 行 `${id%-swe-ommd}` 不去掉 -swe-<n> 尾綴，與 $SESS_ID（<TaskID>）永遠不等，故 stage=mismatch，不發「從中斷處繼續原任務」提示，違反 roles.md「換版以同一 session id 重啟並提示從中斷處繼續」。應改為 `${id%-swe-*}`，與 $SESS_ID=${SESS_TASK%-swe-*} 對稱。

其餘審查：三則 commit 訊息宣稱的目的皆達成（閒置 2 分鐘由 pump.sh 背景呼叫 swe_ommd_dispatch.py auto；監控 pane 只監控與回饋、不派工／換版；OMMD_LIVE_ENV 放寬 Bash 逾時 1800 秒與 500 步；start/reload/ensure 啟動命令已更新；start.sh worktree 驗收放寬至 <TaskID>-swe-<n> 正式任務；swe_facts.py 認正式任務單名 <TaskID>-swe-<n>.md；測試已配套新增/更新）。未繞過防護、無憑證外洩、無衝突標記、reference 檔（SKILL.md／roles.md／scripts.md）已同步更新。

**備註：**
- scripts/py/swe_ommd_dispatch.py 第 181 行註解「試跑或沒有任務 → 直接派下一張」與代碼 `re.search(r"-swe-\d+$", task)` 語義相反（正式任務才進階段判定，試跑與無任務才直接 next），僅為註解文字問題，不影響執行。
- scripts/py/swe_ommd_dispatch.py dispatch() 中 swe-ommd-start.sh 啟動失敗時，已建 worktree 與 handoff/<TaskID>-swe-<n>.md 會殘留，需人工清理，不會自動退回。
