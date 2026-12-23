**Task ID:** PR-452-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #452（分支 `pr/regress-home-guard`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** e6117ff463781c7ea2e8c04d62c143ab417745c8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-452/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-452/PR.diff | 638／11 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-452/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-452/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-452/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `e6117ff463781c7ea2e8c04d62c143ab417745c8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-452-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** e6117ff463781c7ea2e8c04d62c143ab417745c8
**Review：** FAIL
- scripts/regress-acceptance.sh｜實作缺陷｜主迴圈 rc=86（HOME-GUARD 命中 Claude Code 設定或可歸因新增路徑）時只設 HGSTOP，仍照常進入 `if [ "$r" != PASS ]` 的分類鏈；該任務已有 ACCEPTANCE PASS、基準報告未列且有 BASEBIN 時會走到 `base_fails "$s"`，用基準執行檔在新沙盒「再執行一次」剛被判定破壞使用者 Claude Code 設定的同一支腳本，之後才在第 470 行 break。這違反本 PR 宣稱的「命中即中止本輪」（scripts.md／lifecycle.md 同樣寫明）：以絕對路徑或非 $HOME 方式寫真 HOME 的腳本（e2e ZT-901 正是此型），以及列在 .regress-realhome 的腳本會對真 HOME 再造成一次破壞；第二次的快照取在第一次破壞之後，二次破壞（例如並行 session 剛補回的 projects 條目又被清掉）也比對不到。修正：rc=86 時跳過 base_fails（例：elif 條件前加 `[ -z "$HGSTOP" ] &&`，或 86 直接 `newfail+=` 後 break），並在 release-e2e.sh 補一個有 ACCEPTANCE PASS＋REGRESS_BASEBIN 的案例，驗證基準重跑沒有發生。

其餘部分核對無誤：moda_env.py 的 MODA_ENV_CHILD_HOME 金鑰仍以真 HOME 讀取，子行程換 HOME、清 XDG_*、pop 掉變數本身，並檢查必須是已存在的絕對路徑；regress_home_guard.py 的 detect-only／ommd 還原／憑證檔排除／新增路徑歸因／假 HOME 清理都符合檔頭與 reference，測試涵蓋完整；base_fails 內 `[ $? = 86 ]` 取到的是命令替換的結束碼（正確）；HGSTOP 讓報告結尾不再是「新出現：無）」，release.sh:345 不會放行；lib-e2e.sh 會複製 scripts/py/*.py，e2e 可以跑到 guard；checks.md 標出的 moda-master-key 只是路徑與說明文字，不是憑證內容。reference 已同步更新。
