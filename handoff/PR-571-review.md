**Task ID:** PR-571-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #571（分支 `pr/ci-result-cancelled-jobfail`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** d75e4f2be44eadf6bff729ce1ec7776ca2a7b547
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-571/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-571/PR.diff | 10／2 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-571/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-571/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-571/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `d75e4f2be44eadf6bff729ce1ec7776ca2a7b547`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-571-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** d75e4f2be44eadf6bff729ce1ec7776ca2a7b547
**Review：** PASS

判定摘要：PR #571 僅改動三個與主題直接相關的檔（scripts/ci-result.sh、scripts/tests/ci-result-test.sh、reference/scripts.md），並達到 commit 宣稱目的：`run_state()` 新增 jq 分支 `$rs=="completed" and .req_open==0 and (.req_fail|length)>0 then "decided"`，置於「none」之前；run 已完成、--require 的 job 有 failure、build-test 被取消或無結果時，判 `CI FAIL <run> job=…`（exit 1），輸出端既有 `req_fail` 處理（行 200-201 與 skip 分支行 175-176）可直接產出該行；只有沒有失敗 job 的 cancelled run 仍退回較舊 run，全部無結果仍 ERROR，與既有行為（測試 8 的 run 61）相符。reference 檔已同步補上 2026-12-21 PR #552 的判定註記；測試新增「8b」兩段（lint failure＋build-test cancelled → `CI FAIL 62 job=lint`；無失敗 job 時退回舊 run 63 並印 `SKIPRUN 62=無結果`），邏輯逐條追蹤與既有測試分支均無衝突。未發現正確性 bug、未刪除既有行為、無無關改動、未繞過防護，亦無憑證或憑證路徑外洩。（Bash 工具在此 session 不可用，未實際執行離線測試；以上為靜態邏輯驗證。）
