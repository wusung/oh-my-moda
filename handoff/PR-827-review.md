**Task ID:** PR-827-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #827（分支 `pr/swe-hold`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 9e89a896888dec9032c34c9a638fc0a6d27cf1b8
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-827/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-827/PR.diff | 78／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-827/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-827/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-827/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `9e89a896888dec9032c34c9a638fc0a6d27cf1b8`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-827-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 9e89a896888dec9032c34c9a638fc0a6d27cf1b8
**Review：** FAIL
- scripts/py/swe_facts.py｜實作缺陷｜PR 已被退回或衝突的停放單不會進 held。輸入：派工單有 `**停放（lead 裁決）：**`，PR 紀錄屬本分支且未合入、紀錄 Head＝worktree HEAD，worktree 乾淨，verify-fail 比 PR 紀錄新（或 rejected_head 相符）。此時 opened 為真，swe_facts.py:416-425（PR head 行號）先回傳 fix／conflict，走不到 429 行的 held。結果：pump.sh 的 `*)` 分支每 600 秒照催 swe 改 code、不關 tab，herdr-prompt-guard.sh 也擋關 tab（有新鮮備份者除外）。違反本 PR 更新的 automation.md 規則 2「停放且尚未合入 → 階段 held：不催 swe 改 code，關 tab」。HOLD_RE 註解舉例的 D-199 正是有 PR #825 與 verify-fail 的任務。修正方向：held 判定移到 conflict／fix 判斷之前（已合入判定之後），補「退回＋停放」測試。
- scripts/swe-fix-start.sh｜實作缺陷｜held 關 tab 後，規則 10 會自動重派並解除停放。輸入：停放單的 worktree 有未提交改動，verify-fail 比 PR 紀錄新且沒有 `**暫停：**` 行，紀錄比派工單舊（寫入標記即成立）。swe_facts 判 held，pump.sh 關 tab；下一輪 merge_facts 判 fail，該 ID 不在 ACTIVE_IDS（pump.sh:122），swe-fix-start.sh:16-31 只認暫停、等前置 PR、仍開著的 tab 與改派，不認停放標記，於是開新 swe 並寫無標記的新派工單。結果：lead 的停放在未經 lead 派單下失效，名額重新被佔。修正方向：swe-fix-start.sh 對最新 swe 派工單有停放標記者回 SKIP（比照 park_wait.py parked），verifyfail_route.py 對此 SKIP 不推 triage，並補測試。

PR #826 指出的關 tab 防護缺口已修正（held 已列入放行分支並有案例），ORPHAN 改排隊、忽略 fence／引用行也與 commit 訊息相符。本次為只讀審查，未執行測試。

**備註：**
- 主 tree 是改前版本：swe_facts.py 行號由改前行號加 17 推算；pump.sh:122 與 swe-fix-start.sh 行號為主 tree 行號。
- held 判定只在 worktree 存在時生效，且排在 prep/* 回傳之後：prep 分支或尚未建 worktree 的停放單仍會被催。
- D-199、D-187 的 verify-fail 目前有 `**暫停：**` 行，第二項缺陷暫時不會在這兩個任務上觸發。
- checks.md 列的 hooks-test.sh:792-793 疑似憑證不在本 PR 的新增行內。
