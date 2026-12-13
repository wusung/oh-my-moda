**Task ID:** PR-107-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #107（分支 `pr/lead-decision-backlog-map`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 49615f05e82f932c106953b98226d5d06519b5c7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-107/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-107/PR.diff | 16／3 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-107/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-107/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-107/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `49615f05e82f932c106953b98226d5d06519b5c7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-107-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

本 PR（head 49615f05e82f932c106953b98226d5d06519b5c7，+16/−3，4 檔）依 2026-12-14 使用者裁示（起因 SA-208／SA-010／SA-201），將「lead 裁決要和 backlog 狀態、後續單一致」寫入派工規則：roles.md 新增裁決→backlog Status→後續單對照表（延期＝Pending＋Notes、等釐清／等前置＝Blocked、僅需求取消才用作廢、續做不動），並要求同一個 commit 同步改 backlog、開後續單（*-exclude-pm.md／*-clarify-pm.md）、把 PR 紀錄 handoff/<ID>-merge-platform.md 移 handoff/archive/，Reply 逐項貼證據；lifecycle.md 關閉 task PR 段落追加對照表參照；pr_lib.py round_limit 輪數上限步驟拆為步驟 3（依對照表同一 commit 更新 backlog 狀態、開後續單、移 PR 紀錄）＋步驟 4（裁決寫 Reply、最後一行 `**裁決完成：**`），work_audit.py pr-round-limit 追加同一說明並註明「延期≠作廢」。pr_close.py 已存在，引用路徑正確。

所有改動為流程文件與回覆模板字串，無程式碼行為變更；未刪除既有行為、無無關改動、未繞過 git-guard／merge-guard／權限設定、無憑證外洩（checks.md 標記的 pr_lib.py:100「openai-key」為 docstring 中的 Task ID 範例文字，非金鑰，屬誤報），亦無備份／暫存檔與衝突標記。改到的路徑非資源類／策略面，PASS 後可由 platform 自動合併，無須上報使用者。

**Head：** 49615f05e82f932c106953b98226d5d06519b5c7
**Review：** PASS
