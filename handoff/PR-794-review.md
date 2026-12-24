**Task ID:** PR-794-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #794（分支 `pr/pump-120s`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d4928b37e9d9236a2b9873f6dbf5295446136cbb
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/PR.diff | 515／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-794/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d4928b37e9d9236a2b9873f6dbf5295446136cbb`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-794-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d4928b37e9d9236a2b9873f6dbf5295446136cbb
**Review：** FAIL

- scripts/py/pump_bench.py｜實作缺陷｜`run_once` 不檢查驅動腳本的 returncode 與 `SECONDS` 行。驅動失敗（例如 source lib-roles.sh 失敗、區段語法錯誤、假 herdr 輸出與區段預期不符）時 decisions 為空、seconds 為 None，仍印出 `BENCH Nones`；`compare` 對兩份空結果回 `PARITY SAME` exit 0，形成假陽性，而 PR 以此作為「判定不變」的證據。
- scripts/py/pump_bench.py｜實作缺陷｜`compare` 的 docstring 寫「決策逐行相同（且次數相同）」，程式只比對 `decisions`，未比對 `calls`；檔頭宣稱量測子程序次數，但比對結果忽略次數差異。
- .claude/skills/oh-my-moda-workflow/reference/scripts.md｜實作缺陷｜pump_bench 列的 compare 輸出寫 `PARITY SAME|DIFF runs=n/m`，程式實際只印 `PARITY SAME` 或 `PARITY DIFF`，不含 runs=n/m。
- scripts/tests/test_deploy_contains_batch.py｜實作缺陷｜`test_memo_does_not_change_check_results` 名稱與 docstring 宣稱驗證 MemoCtx 結果與舊版一致，本體只檢查 DEPLOY-MISSING 行格式；批次與逐 ID 的比對兩側都經 MemoCtx，沒有任何測試直接比對改動前 L.Ctx 的輸出，「判定不變」未被測試覆蓋。

正式推進器路徑經讀碼核對，未發現缺陷：pump.sh 規則 6 的批次範圍為 Deployed 且驗收非 fresh，是原判斷路徑所需 ID 的超集，無漏查；行首 DEPLOY-* 對應的退出碼（MISSING 1、SLOT 3、SLOT-QA 4、其餘 0）與原逐 ID 退出碼一致；批次無輸出行的 ID 退回逐 ID 呼叫；pump.sh 只有 `set -u` 無 `set -e`，空陣列展開在 bash 4.4 以上安全；MemoCtx 只快取 `git()` 的唯讀查詢，寫入（input 不為 None）不快取。限制：本審查只有 Read／Grep／Glob 與 Edit，未執行任何測試，上述結論來自讀碼。判定 FAIL，退回 coordinator 修正 pump_bench.py 的假陽性與兩處描述不符、並補足或改名 memo 測試後重推。
