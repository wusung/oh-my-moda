**Task ID:** PR-697-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-184 的 PR #697（swe 分支 `D-184-swe-20262305`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** cbb3a6714090582e2b69ee645ced63acfe164bee
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-697/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-184 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-184-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-697/PR.diff | 1162／83 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-697/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-697/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `cbb3a6714090582e2b69ee645ced63acfe164bee`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-697-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** cbb3a6714090582e2b69ee645ced63acfe164bee
**Review：** PASS

摘要：已讀完整份 diff、REQ-307，以及 worktree 內的 loop_.rs、prompt_answer.rs、prompt_text.rs、file_gate.rs、file_access.rs。只讀審查，未執行測試；測試結果以 CI 為準。

範圍：REQ-307 建議里程碑允許分兩張 PR。本張涵蓋 MCP、webfetch、其他工具與 bash 提示行（FR-307-01～03、05～15 中不涉及 write／edit 的部分）。write、edit 的內容與差異（FR-307-04，AC-307-05～09、11、12，以及 13、15、17 的對應部分）留待第 2 張，合入本張後 D-184 尚未完成。

核對結果：提示使用與執行端相同的 merge_global_args；webfetch 顯示解析後的網址，主機不含帳密；檔案工具顯示 gate_args 展開後的路徑。續行縮排 6 格、特殊鍵加引號，內容到不了參數欄或行首。省略以單一值計算，網址、鍵與 bash 指令不省略；1,500 行警告與三行提示的順序符合 FR-307-15。拒絕訊息、stderr 與 --permission-prompt-tool 仍用原本的摘要與參數。分類器失敗後的詢問改用同一函式，非 TTY、EOF、讀取錯誤仍為拒絕。

自動檢查列出的項目：scripts/module-baseline.json 只下修兩個基準值（1140→1136、102→101）；docs/usage.md 與 swe 筆記都與任務相關；測試用 MCP server 只新增 STUB_ABOUT，預設行為不變。

測試限制（不阻擋）：notebook_edit、websearch 沒有註冊，AC-307-10 由單元測試涵蓋；子代理沒有 MCP 工具，AC-307-14 的子代理部分以 webfetch 驗證。
