**Task ID:** PR-828-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #828（分支 `pr/swe-hold`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 791e4e621e84e45a4f7d2be4a3b1457c0b0d3a96
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-828/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-828/PR.diff | 111／5 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-828/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-828/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-828/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `791e4e621e84e45a4f7d2be4a3b1457c0b0d3a96`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-828-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 791e4e621e84e45a4f7d2be4a3b1457c0b0d3a96
**Review：** FAIL
- scripts/py/swe_facts.py｜實作缺陷｜`task_held`（PR head 約 115～118 行）以 mtime 取最新派工單，舊停放單被再編輯後會蓋過較新的派工單。重現：`D-X-swe-100.md` 有停放標記 → lead 派 `D-X-swe-101.md`（無標記）→ swe-101 開 PR、關 tab → 之後在舊單 100 追加任一行（例：Done）→ PR 被退回 → `swe-fix-start.sh:20` 回「停放中」，`verifyfail_route.py:35` 只記一次 log、不推 triage，退回單從此無人處理。違反本 PR 宣稱的「lead 派新單後自然解除」。`park_wait.latest_task_ticket`（scripts/py/park_wait.py:181）正是為此改用 swe 編號、不比 mtime。修法：比照該函式選單，補「舊單再編輯仍以新單為準」測試。
- scripts/py/swe_facts.py｜實作缺陷｜`task_held` 的 glob `{tid}-*swe-*.md` 未過濾標籤，會把同前綴的其他任務當成本任務；handoff/ 現有 `D-100-backport-v0.10.0-rel-swe-20262212.md` 這類檔名。重現一：`D-100-swe-5.md` 有停放標記，之後寫過較新的 `D-100-backport-v0.10.0-rel-swe-6.md`（無標記）→ `held D-100` 回 1 → D-100 退回時推進器重開 swe，停放失效。重現二：反向，backport 單有標記且 mtime 最新 → D-100 的修正被誤擋。修法：檔名扣掉 `<tid>-` 後須完整符合 `(?:rel-)?swe-[0-9]+`（park_wait.py 的 `TASK_LBL_RE`），補 backport 同前綴測試。

本輪只讀，未執行測試。其餘核對：held 先於 conflict／fix 判斷；pump.sh、herdr-prompt-guard.sh、swe_close.py 的 held 分支與 verifyfail_route.py 的前綴比對，讀碼符合 commit 目的。未見繞過防護、憑證內容、備份檔或無關改動。checks.md 列的 hooks-test.sh:792～793 疑似憑證不在本 PR 的改動行內。

**備註：**
- held 判定只在 worktree 存在時生效，且排在 prep/* 回傳之後；prep 分支或尚未建 worktree 的停放單仍會被催。
- `swe_close.py` 的 `DONE_STAGES` 未含 held：其他 swe 最近的 prompt 或「執行者」單引用到停放任務時，可能被當成改派未完成，關 tab 延後至上限。
- 停放標記的寫法只記在 automation.md 與 scripts.md；lead 依循的 roles.md 若一併寫明較不易漏。
