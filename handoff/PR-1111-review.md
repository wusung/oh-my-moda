**Task ID:** PR-1111-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #1111（分支 `pr/unexecuted-cmd-guard-ommd`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 8719c73e30b30663473d67e1a119ffbf864cb8dd
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1111/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1111/PR.diff | 30／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1111/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1111/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1111/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `8719c73e30b30663473d67e1a119ffbf864cb8dd`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1111-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 8719c73e30b30663473d67e1a119ffbf864cb8dd
**Review：** FAIL

檢查摘要：PR 只改三個檔（guards.md 說明欄＋1 字、unexecuted-cmd-guard.sh 新增 ommd 每行 JSON 會話檔正規化 map() ＋15 行、hooks-test.sh 新增 o1～o4 四組 ommd 驗收案例＋14 行），30 改 1 與 handoff 一致；無無關改動、無刪除既有行為、無防護繞過、無憑證／暫存檔／衝突標記；未觸資源類／策略面路徑（PASS 後可由 platform 自動合併，不需 user-merge）。JQ_TURNS 新增的 jq 程式括號平衡、與 jq 1.7.1 相容（無欠括號的二元 `+`），o2～o4 的 expect deny/allow 語義皆可由現有邏輯正確產生，guards.md 表格欄位已同步。

唯一缺陷（可重現）：
- scripts/tests/hooks-test.sh｜實作缺陷｜新增 o1 案例的 why 斷言（緊接 `expect deny "ommd 回覆列出 git commit 但未呼叫工具 → block"`）要求阻擋理由含「commit -m」，但 unexecuted-cmd-guard.sh line 30-31 將命令截斷為前 4 個 whitespace-delimited token（`.`[0:4]`，實得「git -C $WT commit」），理由不含「commit -m」；`why`（line 125）以 `grep -qF` 斷言，故該斷言必失，NFAIL>0 後腳本結束碼為 1（line 1069-1072），不符「測試必須全部通過」的 CI 必要規範。（同樣的四 token 截斷也讓既有 line 755 的 why「commit -m」無法達成，預先存在；本 PR 新增的 o1 同樣無法通過，故列為本 PR 缺陷。）修正方向：把新增 o1 的 why 子字串改為「git -C $WT commit」，或放寬截斷；二擇一由 PR 作者在同一分支修正後重推。
