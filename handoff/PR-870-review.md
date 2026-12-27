**Task ID:** PR-870-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #870（分支 `pr/ommd-live-2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** f517f122541755eca913cba1b8e4bc7e31308973
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/PR.diff | 538／35 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-870/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `f517f122541755eca913cba1b8e4bc7e31308973`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-870-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** f517f122541755eca913cba1b8e4bc7e31308973
**Review：** PASS

已讀完 checks.md、files.txt 與完整 diff，並核對六筆 commit 訊息與實作：
- swe-ommd 由試跑轉正式接任務：swe_ommd_dispatch.py 新增（派正式任務、取號、從 main 建 worktree／分支、cherry-pick 試跑成果、寫交接單、呼叫 start.sh 並送「請執行 <交接單>」、核對 .swe-ommd-session）；pump.sh 閒置 2 分鐘改為背景呼叫 dispatch auto；ommd-watch-monitor.sh 移除無違規時的寫紀錄／叫醒 triage；ommd-agent-report.sh 預設閒置 600→120 秒。
- 執行環境：lib-roles.sh 新增 OMMD_LIVE_ENV（Bash 逾時 1800 秒、500 步、OMMD_TRUST_WORKSPACE=1），start／reload／ensure 統一使用，取代各自硬編碼。
- worktree 驗證放寬接受 <TaskID>-swe-<n>（正式任務，可開 task PR）與 <TaskID>-swe-ommd（試跑）；start.sh 對應檢驗。
- swe-ommd-reload.sh 以 ${id%-swe-*} 與 ${SESS_TASK%-swe-*} 對稱，修正正式任務換版被誤判為 mismatch；swe_facts.py 認正式任務單 <TaskID>-swe-<n>.md；work_audit.py 不將 ommd 在做的正式任務誤報為 ORPHAN。
- 測試：新增 test_swe_ommd_dispatch.py（169 行），並補充 test_ommd_idle、test_swe_ommd_reload_busy、test_work_audit 配套。
- SKILL.md／roles.md／scripts.md 已同步更新常駐與正式接任務說明。

自動檢查：無衝突標記、無備份／暫存檔、無憑證外洩、未碰 crates/，亦未碰 scripts/py/pr_policy.py（非資源類／策略面，PASS 後可由 platform 以腳本 merge commit 合併）。

判定：全部 commit 宣稱達成；無可重現的缺陷（無輸入／狀態→錯誤結果的 file:line）、無錯誤被吞、無刪除既行必要行為、無繞過防護（hooks／git-guard／merge-guard／權限設定）、無憑證外洩、無流程改動未同步更新 reference 檔。判 PASS。

**備註：**
- swe_ommd_dispatch.py pr_heads 硬編碼 GitHub repo `wusung/oh-my-moda`；換 repo 時需同步修改（設計取捨，非缺陷）。
- pump.sh 在 PUSH 時 touch 計時檔，行為依賴 ommd_idle.py 的計時刪除（兩者未同步於本 PR 變更），可觀察但不構成缺陷。
- dispatch() 固定以 "auto" 權限模式啟動 ommd，符合推進器自動派工設計；人工派工由 lead 直接呼叫 start.sh 並自行選擇權限模式。
