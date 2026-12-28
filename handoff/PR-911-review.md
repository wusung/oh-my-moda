**Task ID:** PR-911-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #911（分支 `pr/flow-tools-v2`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 2b106aa32f227cf337016fb8076731b4e5692118
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-911/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-911/PR.diff | 69／19 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-911/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-911/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-911/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `2b106aa32f227cf337016fb8076731b4e5692118`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-911-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 2b106aa32f227cf337016fb8076731b4e5692118
**Review：** PASS

判定摘要：本 PR（pr/flow-tools-v2，2 個 commit）僅改動 flow 推進器與 hooks 的流程基礎設施，未碰資源類／策略路徑（pr_policy.py 無異動），也無備份／暫存檔、衝突標記、重複巢狀目錄或憑證外洩（checks.md 已核對）。各改動均能回到 commit 訊息宣稱的目的，未發現可重現的缺陷、未達成的驗收條件或防護繞過：

- scripts/hooks/herdr-prompt-guard.sh：redo_next 僅於快取缺失或超過 300 秒才呼叫，避免每次 tab create 都吃 16.9 s（超過 hook 10 s 上限）；快取讀寫路徑與 pump.sh 一致（pump.sh:29 `CD=$COORD/.pump`，均為 `$COORD/.pump/redo-next.ts`），缺失時回退 redo_next，Redo 末一格保留防護未變弱。
- scripts/lib-roles.sh lead_msg：僅補充說明，不改邏輯；CAP 由 pump.sh 每輪從 .pump/swe-cap 重讀，lead_msg 不覆蓋呼叫端傳入的 CAP（如 smoke-test S5 的 CAP=4）。
- scripts/pump.sh：每輪重讀 CAP（預設 2）、每輪寫 redo-next.ts 快取供 hook 讀取；NIM 限流下限（CAP 等於 auto 區間下限）時不推新 Pending 派工，判定交給 swe_cap.py throttle-check，未在 bash 內新增限流邏輯；swe-redo 啟動與 backlog/deploy-fail 迴圈維持原行為。
- scripts/py/swe_cap.py：新增 `throttle-check <cap>`，自動模式且 cap 等於下限時 exit 0（限流中），否則 exit 1；非自動模式 exit 1。
- scripts/py/swe_ommd_dispatch.py：新增 nim_limited() 讀取 NIM 限流狀態（讀不到或不合法→False）；auto() 改為 wait/done 歸零 given、NEXT_STAGES 其餘階段只重設 told（暫停持續至換版或真正完成）、start/dev/handoff 在 NIM 限流中不提示、不計次、不換下一張，與 commit 訊息及 roles.md NIM 限流 10 RPM 相符，未繞過任何防護。
- scripts/tests/test_sandbox_gc.py：以 fake_proc 取代真實 /proc 行程，並將 WT_SWEOMMD_PROC 固定指向測試目錄下的假 /proc；靜態追蹤 proc_guard.probe 與 fake_proc.add 契約（PWD 會進入證據），各斷言與預設 KEEP/DEL 判斷相符。

**備註：**
- scripts/py/swe_cap.py `throttle-check` 分支讀取 `old, _ = read_cap(r)`，`old` 未使用，屬冗餘，不影響邏輯，可在下次修訂移除。
- 本審查僅靜態追蹤邏輯與引數契約（未執行 unittest，因會話無 Bash 建制）；建議平台合併前再以 `python3 -I -m unittest discover -s scripts/tests -p 'test_*.py'` 跑一次 scripts/tests，確認 sandbox_gc 與 swe_cap 新增 CLI 無迴歸。
