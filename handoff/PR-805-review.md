**Task ID:** PR-805-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #805（分支 `pr/d125-verdict`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** c7ac16630e1ef2e4b42cfa3119dc4587bfbbacf5
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/PR.diff | 334／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-805/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `c7ac16630e1ef2e4b42cfa3119dc4587bfbbacf5`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-805-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** c7ac16630e1ef2e4b42cfa3119dc4587bfbbacf5
**Review：** PASS

審查範圍：PR.diff 全部 8 檔（334 增／7 刪），逐行讀碼。核對重點：acc_stale.py 的 verdict_section、verdict_applies（rc 等值、vX.Y.Z 僅對正式版、新舊格式、fail-closed）、pump_verdict、slot_deps／read_stamp 的例外處理、main() 的 CLI 分派；deploy_slots.py 新增非物件 JSON 守門（第 42–43 行）；lib-roles.sh acc_verdict 傳入的 $STAMP（第 213 行定義）與 $ROOT 皆已定義，STAMP 路徑下的 lines/ 與 deploy_slots 的讀取位置一致；ACCEPT-procedure-pm.md 步驟 4 含判定版本行且位於 ACCEPTANCE 行之前，符合 test_d 斷言；三份 reference 的改動與程式行為一致（scripts.md 已移除 done-audit.sh 為 acc_verdict 呼叫端的誤述，done-audit 改由 done_verdict.py 判定，與 done-audit.sh 第 31 行相符）。未發現繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑、備份暫存檔、衝突標記、無關改動。本審查為唯讀，未執行測試，判定依讀碼。已知既有行為（coordinator 於 D-125-pump-verdict-coordinator.md 記為「確認可接受」）：PASS 不對應目前部署時，推進器改推 pm-judge-<ID>（1800 秒冷卻），不派 qa 重驗；屬流程設計待 coordinator 另案確認，不擋本 PR。
