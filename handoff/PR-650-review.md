**Task ID:** PR-650-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #650（分支 `pr/push-policy-acceptance-name`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** ccf6bb7ffda9ab209e5c6b66e59bc014c5300647
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-650/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-650/PR.diff | 176／12 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-650/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-650/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-650/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `ccf6bb7ffda9ab209e5c6b66e59bc014c5300647`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-650-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** ccf6bb7ffda9ab209e5c6b66e59bc014c5300647
**Review：** PASS

摘要：以靜態閱讀審查完整 diff，並對照主 tree 的 pr_policy.py、pre-commit、push-remote.sh 與既有測試；本角色沒有 Bash，未執行任何測試。

檔名例外只在原因為「憑證相關檔名」時生效，限 `oh-my-moda/tests/acceptance/` 的 .sh／.py；規則文件、符號連結、其他目錄與其他副檔名照擋，內容仍由 pre-commit 與 push-remote.sh 的 gitleaks 掃描。`--staged` 只在 main 且有 origin/main 時檢查，取「本次暫存」與「和 origin/main 不同」的交集，同步 origin 帶入的檔案不會誤擋；git diff 失敗回 exit 2，hook 拒絕 commit。pre-commit 新增的一行在 gitleaks 之前，未略過原有檢查。推送模式的輸出與結束碼不變。guards.md、release.md、scripts.md 已同步。

自動檢查列出的疑似憑證（guards.md:8、12，hooks-test.sh:727、728）都不在本 PR 新增的行內。

非阻擋觀察：hooks-test.sh 的 PC5／PC6 放在 shellcheck 判斷之外；機器沒有 shellcheck 時 PC1～PC4 不執行，`git clean -qfd` 會刪掉尚未有追蹤檔的 scripts/ 與 acceptance/ 空目錄，PC5／PC6 會因寫檔失敗而誤報 FAIL。只影響沒有 shellcheck 的測試環境，可日後在 clean 之後補 `mkdir -p`。
