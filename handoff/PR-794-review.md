**Task ID:** PR-794-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #794（分支 `pr/pump-120s`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** dd31a1112cc0aa21fb63f3d5f990b6ac8746db49
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/PR.diff | 498／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `dd31a1112cc0aa21fb63f3d5f990b6ac8746db49`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-794-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** dd31a1112cc0aa21fb63f3d5f990b6ac8746db49
**Review：** FAIL
- scripts/py/pump_bench.py｜實作缺陷｜run_once（:126）以 check=False 執行 driver 且不檢查結束碼；driver 在規則區段前失敗時不產生 SECONDS 與 QA 列，BENCH 印 None、decisions 為空。compare（:139-143）對兩份皆空的結果回傳 True 並印 PARITY SAME，A/B 決策比對會把兩版都失敗的情況判為通過。修正：driver 失敗或缺 SECONDS 列時 exit 非零；compare 要求兩側 decisions 非空且含 QA 列。

已逐行核對 pump.sh 規則 6 批次段、deploy_contains.py 的 MemoCtx 與批次退出碼映射，未見缺陷：批次只納入 Deployed 且驗收非 fresh 的 ID；行首退出碼對應 MISSING 1、SLOT 3、SLOT-QA 4、其餘 0，與逐 ID 呼叫一致；無輸出的 ID 退回逐 ID 呼叫；r6_dc 為空時 deploy_contains 走用法分支（exit 2，stdout 無輸出）；MemoCtx 只快取無 input 的唯讀 git 呼叫。以上為讀碼判定，未實際執行測試或量測。缺陷只影響量測工具的 A/B 驗證，不影響推進器production路徑。
