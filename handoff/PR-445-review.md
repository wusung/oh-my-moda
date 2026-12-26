**Task ID:** PR-445-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #445（分支 `pr/qa-deployed-precheck`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 187201c063e1a25caa40229da5b876e051630808
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-445/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-445/PR.diff | 340／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-445/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-445/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-445/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `187201c063e1a25caa40229da5b876e051630808`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-445-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 187201c063e1a25caa40229da5b876e051630808
**Review：** PASS

摘要：改動達成 commit 宣稱目的——派 qa 前以 scripts/py/deploy_contains.py 核對任務在 main 的合併（含後續修正合併）是否全在 deployed.json 部署 hash 內，不在則不派 qa、推 lead 一次（6 小時冷卻）；lifecycle.md §5 C.1 補上「合入 main 不標 Deployed」，lifecycle.md 規則 6 與 scripts.md 腳本表同步更新。已核對相依介面：main_merges.merges(ctx) 回傳 (sha, 分類, 鍵) 三元組、pr_lib.Ctx.git 回傳 (rc, out, err) 且支援 timeout、ctx.rs＝"oh-my-moda"，用法一致；合併清單路徑 ~/.local/state/oh-my-moda/release/manifest/v<semver>.txt 與第一欄為完整 main 合併 sha，均與 lib-release.sh（MANI、tag_manifest、contains）一致；部署紀錄預設路徑與 deploy-ommd.sh STAMP 一致。pump.sh 用 `dm=$(...) || { push ...; continue; }`，只有 MISSING 會 exit 1，非預期錯誤由 safe_main 轉為 DEPLOY-UNKNOWN 加 exit 0（不擋 qa）。這是刻意的失敗時放行設計，不屬於吞錯缺陷。改動未刪除既有行為，也沒有繞過防護、外洩憑證或留下備份暫存檔；測試涵蓋合入後才部署、祖先、最新修正、release 線 cherry-pick、main 上 cherry-pick 不算、以合併清單為準、scripts-only 免查、修正只動 docs、舊流程退回帶 ID 的 commit（含 ID 邊界）、沒有部署紀錄、用法錯誤。小瑕疵（不擋合併）：pump.sh 推 lead 的訊息寫「lifecycle.md §4.2 C.1」，現行章節是 §5（標題註明原 §4.2），仍可對應，下次順手改成 §5 即可；每個 ID 都重跑一次 main_merges 與 Deploy 初始化（兩次完整 git log），Deployed 項目多時推進器每輪成本會線性增加，目前規模可接受。
