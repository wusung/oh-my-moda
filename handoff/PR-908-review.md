**Task ID:** PR-908-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #908（分支 `pr/flow-tools-fixes`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 2507f2e51efdec5c891ab8c341c3b8d170ab4750
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-908/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-908/PR.diff | 58／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-908/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-908/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-908/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2507f2e51efdec5c891ab8c341c3b8d170ab4750`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-908-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2507f2e51efdec5c891ab8c341c3b8d170ab4750
**Review：** FAIL
- scripts/tests/test_sandbox_gc.py｜實作缺陷｜test_classify_and_apply（diff @ -85,7 +86,7 @）：在 self.t/"proc" 建立假 /proc 行程（pid 301，cwd=str(qa-v09acc)），卻沒把 WT_SWEOMMD_PROC=str(self.t / "proc") 傳給 self.run_gc()；sandbox_gc.py 故讀真實 /proc，沒有任何行程 cwd 證據落在該暫存目錄，qa-v09acc（閒置 40 小時 ≥ normal 保留 24 小時）會被判 DEL，與斷言的 KEEP 衝突 → CI 測試不可通過。與同檔其餘四個測試（皆傳 WT_SWEOMMD_PROC）不一致。

**備註：**
- herdr-prompt-guard.sh check_cap：優先讀 $COORD/.pump/redo-next.ts 快取，過期或無快取才呼叫 redo_next（避免 16.9 s > hook 10s 上限）；pump.sh 同一輪寫入同一檔（$CD=$COORD/.pump，路徑一致）。設計取捨，非缺陷。
- pump.sh CAP 每輪從 $COORD/.pump/swe-cap 重讀（lib-roles.sh lead_msg 同）；NIM 自動下限時不推新 Pending 派工，swe_cap.py 讀不到則 fail-open 仍派送。設計取捨。
- swe_ommd_dispatch.py auto()：("wait","done") 歸零 given；decide/held/fix/conflict/unknown 不再對 ommd 送催訊息、也不歸零（gave==task 保持暫停至換版或完成）；start/dev/handoff 在 NIM 限流中不提示、不計次。行為變更，非缺陷。
- 建議併修（非阻塞）：herdr-prompt-guard.sh 在 set -u 下讀取快取，若 $COORD/.pump/redo-next.ts 為空/損毀使 ts 未設定，$((now - ts)) 會中止 shell；建議 ts=${ts:-0}、rn=${rn:-}。
