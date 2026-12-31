**Task ID:** PR-1123-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #1123（分支 `pr/gh-actions-quota`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 39bc95ffadd26638f16a1f7387c1f45eae882b6b
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1123/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1123/PR.diff | 96／22 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1123/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1123/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1123/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `39bc95ffadd26638f16a1f7387c1f45eae882b6b`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1123-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 39bc95ffadd26638f16a1f7387c1f45eae882b6b
**Review：** PASS

審查摘要：四檔改動全部讀完，與三則 commit 訊息宣稱目的一致（降低 Actions API 用量：poll 間隔 10→40 秒、找到 run 後改單筆 run polling；限流時讀回應標頭（retry-after / x-ratelimit-reset）等到重置，超過 QUICK_WAIT 拋 Limited → 最後一行 QUICK LIMIT，exit 75，非程式失敗；ci-result.sh 將 gh auth status 失敗且輸出含 "rate limit" 時改印 "CI ERROR GitHub API 限流"，不再混為「gh 未登入」）。

正確性：api()／back_off()／gh_retry() 三層限流處理正確地傳遞 end 期限，wait() 在找到 run 後改查單一 run（run["id"]／run["html_url"]）並用 gh_retry 取 log，dispatch／summary／check／main 呼叫簽名與例外處理（except Limited → QUICK LIMIT，return 75）彼此相符；headers 解析（partition "\n\n"、status 欄位取第 2 欄）無空頭／無標頭崩潰風險；cleanup 的 finally 於 Limited 時仍會刪除暫存分支。

測試：scripts/tests/test_quick_test.py 新增兩測試皆可通過（限流 reset＝0 → 約 1 秒後重試、QUICK PASS u7；reset 遠未來 → QUICK LIMIT、rc 75、不寫成 QUICK FAIL、cleanup 的 DELETE 仍會執行）。scripts.md 與 ci-result.sh 與行為一致。

備註：
- NO_SLOT 常數值 75 與 Limited 的 exit 75 相同，但 NO_SLOT 僅在 local_check 內部比對，main 回傳 75 僅來自 Limited，不會混淆，非缺陷。
- wait() 找到 run 後若單一 run 查詢回傳非 JSON／非 200，會保留舊 run 並持續 sleep poll 直到 QUICK_WAIT 逾時再 Fail；屬既有容忍行為的延續，不列為缺陷。
