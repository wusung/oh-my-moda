**Task ID:** PR-222-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #222（分支 `pr/sa-210-req207-fixed-bar`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 63f1427c02d80b8d9a1f87914c521109b3ecd47e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob／Edit／Write；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-222/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-222/PR.diff | 8／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-222/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-222/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-222/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `63f1427c02d80b8d9a1f87914c521109b3ecd47e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-222-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 63f1427c02d80b8d9a1f87914c521109b3ecd47e
**Review：** PASS

本 PR 僅改動 oh-my-moda/docs/requirements/sa/REQ-207-interactive-layout.md（8 增／1 刪），符合 commit 訊息「SA-210: REQ-207 補固定底部區（使用者 2026-12-16 截圖）」的宣稱目的：補充固定底部區規格（進度列／上分隔線／輸入列❯ ／下分隔線／狀態列／模式列）、驗收 AC-207-14（螢幕最後 6 列結構）與 AC-207-15（固定終端大小 pty 實測，禁止僅以管道輸出驗收），並寫入開放問題已決項與變更紀錄。三處新增內容（行為說明、FR-207-14、AC-207-14/15）與開放問題已決項互相一致；交叉引用 FR-207-07（不得印獨立 assistant 標籤行）、REQ-076（SA-096 statusline 互補）、REQ-154、REQ-200 均存在；提示符採截圖顯示的 `❯ `，文中已註明「官方文件未規定確切符號，以截圖為準」，與既有 FR-207-09 的 `> ` 並存，屬以使用者截圖為準的規格補充，非缺陷。引用的證據截圖 docs/evidence/SA-210-cc-fixed-bar-20261216.png 存在；checks.md 自動檢查無備份暫存檔、衝突標記、憑證外洩，亦未觸碰 scripts／hooks／.claude／.github／AGENTS.md；無無關改動，亦無刪除既有行為或繞過防護。建議 PASS，由 platform 以 merge commit 合入 main。
