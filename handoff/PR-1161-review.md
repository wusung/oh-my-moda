**Task ID:** PR-1161-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #1161（分支 `pr/callsite-lint`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 71a0061c630056a1a17c79be61add7de5a759bef
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1161/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1161/PR.diff | 196／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1161/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1161/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1161/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `71a0061c630056a1a17c79be61add7de5a759bef`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1161-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 71a0061c630056a1a17c79be61add7de5a759bef
**Review：** PASS

改動達成 commit 宣稱的目的：新增 `scripts/py/callsite_lint.py`、清單 `scripts/callsites.json` 與 unittest，CI `lint` job 加一步執行，reference/scripts.md 同步更新。196 行新增、0 行刪除；未見刪除既有行為、繞過防護、憑證外洩或備份檔。

查證方式：以 Grep 掃本地工作樹（不是 PR head 的獨立 checkout），五條規則的非測試呼叫次數與清單一致。unittest 由既有 scripts-e2e 的 `unittest discover` 收錄。本輪工具無法執行腳本，也沒有讀到本 head 的 CI 結果。

**備註：**
- `docs/architecture/POLICY-ENTRY-AUDIT/callsites.md` 第 25 行建議由 `module_lint.py` 呼叫、CI 不加步驟；本 PR 改為在 `.github/workflows/ci.yml` 獨立加一步。功能等效，設計文件可同步修正。
- 同一文件第 27 行建議把清單納入需要 lead 審查的路徑；本 PR 未改 `scripts/py/pr_policy.py`，目前「理由由 lead 確認」只靠 docstring 約定。
- `scripts/py/callsite_lint.py:30-31`：`#[cfg(test)]` 標在以 `,` 結尾的欄位或 match 分支時，`skip` 可能延續到後面的正式程式而漏計。本次 Grep 未找到現存案例，屬潛在盲點。
- `scripts/py/callsite_lint.py:21`：字串只處理單行的一般字串；多行字串、raw string 與字元常值 `'"'` 可能造成誤計或漏計。
