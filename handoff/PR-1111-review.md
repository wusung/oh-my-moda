**Task ID:** PR-1111-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #1111（分支 `pr/unexecuted-cmd-guard-ommd`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 441b9462b4245767177a7234f8d59cb281158143
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1111/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1111/PR.diff | 27／0 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1111/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1111/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1111/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `441b9462b4245767177a7234f8d59cb281158143`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1111-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 441b9462b4245767177a7234f8d59cb281158143
**Review：** FAIL

- scripts/hooks/unexecuted-cmd-guard.sh｜實作缺陷｜第 23–24 行把同一則 ommd 回覆轉成「tool_use 在前、text 在後」；第 35 行遇 tool_use 才清空 tail，呼叫工具前的說明文字因此留在 tail 被當成最終回覆檢查，造成誤擋。重現（依程式碼推導，本輪只讀、未執行）：三行會話 {"type":"user","text":"看狀態"}、{"type":"assistant","text":"先確認狀態，再決定要不要 git push","tool_calls":[{"arguments":{"command":"git status"}}]}、{"type":"assistant","text":"目前乾淨。"} → missing 含 git push，輸出 block；相同對話的 Claude Code 格式（text、tool_use、text 依序）會放行。修法：第 23、24 行兩個陣列對調（text 在前、tool_use 在後），並在 hooks-test.sh 補此 allow 案例。

三個驗收案例的 diff 內容與交接單 PROC-unexecuted-guard-ommd-format-coordinator 的條文相符；依推導，對調順序後三案的預期結果不變。Claude Code 格式的記錄不受正規化層影響。

**備註：**
- 第 23 行 id 取 .tool_call_id，ommd 的 HistoryToolCall 欄位名為 id（history.rs 第 77 行），結果恆為空字串；後續邏輯未使用 id，無行為影響。
- 所有 ommd 工具呼叫都標成 name:"Bash"；非 Bash 工具的 command 為空字串，不影響比對。
- checks.md 列出的 hooks-test.sh:849、850 moda-master-key 不在本 PR diff 的新增行內。
- reference/guards.md 的 unexecuted-cmd-guard 列可順帶註明支援 ommd 會話格式。
