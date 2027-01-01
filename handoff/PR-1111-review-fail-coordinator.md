**Task ID:** PR-1111-review-fail
**From:** pr-merge.sh（自動產生）
**To:** coordinator（wD:p12）
**Background:** coordinator 的 PR #1111（`pr/unexecuted-cmd-guard-ommd`，https://github.com/wusung/oh-my-moda/pull/1111）review 不通過；PR 未合併，main 沒有變動。
**Steps:**
1. Read 下方各段退回意見與 /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1111-review.md 的 Reply 區。
2. 要修：在原分支 `pr/unexecuted-cmd-guard-ommd` 修正、commit，以 pr-open.sh 重推（PR head 變動 → 推進器自動重開 review tab 審新 head）。
   不修：在 GitHub 關閉 PR，並刪除分支。
3. 處理結果寫在本單 Reply。不要自行 gh pr merge（合併只由 pr-merge.sh 執行）。

## 退回（head 441b9462b4245767177a7234f8d59cb281158143）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `441b9462b4245767177a7234f8d59cb281158143`；handoff/PR-1111-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-1111-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-1111-review.md）]
> 
> **Head：** 441b9462b4245767177a7234f8d59cb281158143
> **Review：** FAIL
> 
> - scripts/hooks/unexecuted-cmd-guard.sh｜實作缺陷｜第 23–24 行把同一則 ommd 回覆轉成「tool_use 在前、text 在後」；第 35 行遇 tool_use 才清空 tail，呼叫工具前的說明文字因此留在 tail 被當成最終回覆檢查，造成誤擋。重現（依程式碼推導，本輪只讀、未執行）：三行會話 {"type":"user","text":"看狀態"}、{"type":"assistant","text":"先確認狀態，再決定要不要 git push","tool_calls":[{"arguments":{"command":"git status"}}]}、{"type":"assistant","text":"目前乾淨。"} → missing 含 git push，輸出 block；相同對話的 Claude Code 格式（text、tool_use、text 依序）會放行。修法：第 23、24 行兩個陣列對調（text 在前、tool_use 在後），並在 hooks-test.sh 補此 allow 案例。
> 
> 三個驗收案例的 diff 內容與交接單 PROC-unexecuted-guard-ommd-format-coordinator 的條文相符；依推導，對調順序後三案的預期結果不變。Claude Code 格式的記錄不受正規化層影響。
> 
> **備註：**
> - 第 23 行 id 取 .tool_call_id，ommd 的 HistoryToolCall 欄位名為 id（history.rs 第 77 行），結果恆為空字串；後續邏輯未使用 id，無行為影響。
> - 所有 ommd 工具呼叫都標成 name:"Bash"；非 Bash 工具的 command 為空字串，不影響比對。
> - checks.md 列出的 hooks-test.sh:849、850 moda-master-key 不在本 PR diff 的新增行內。
> - reference/guards.md 的 unexecuted-cmd-guard 列可順帶註明支援 ommd 會話格式。

## 退回（head 8719c73e30b30663473d67e1a119ffbf864cb8dd）：review agent FAIL

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **Review agent：FAIL**（head `441b9462b4245767177a7234f8d59cb281158143`；handoff/PR-1111-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-1111-review-fail-coordinator.md）修正後重推；不合併。
> [comment wusung] **Review agent：FAIL**（head `8719c73e30b30663473d67e1a119ffbf864cb8dd`；handoff/PR-1111-review.md，1 項意見）
> 
> 已交 coordinator（handoff/PR-1111-review-fail-coordinator.md）修正後重推；不合併。
> [review agent 判定（handoff/PR-1111-review.md）]
> 
> **Head：** 8719c73e30b30663473d67e1a119ffbf864cb8dd
> **Review：** FAIL
> 
> 檢查摘要：PR 只改三個檔（guards.md 說明欄＋1 字、unexecuted-cmd-guard.sh 新增 ommd 每行 JSON 會話檔正規化 map() ＋15 行、hooks-test.sh 新增 o1～o4 四組 ommd 驗收案例＋14 行），30 改 1 與 handoff 一致；無無關改動、無刪除既有行為、無防護繞過、無憑證／暫存檔／衝突標記；未觸資源類／策略面路徑（PASS 後可由 platform 自動合併，不需 user-merge）。JQ_TURNS 新增的 jq 程式括號平衡、與 jq 1.7.1 相容（無欠括號的二元 `+`），o2～o4 的 expect deny/allow 語義皆可由現有邏輯正確產生，guards.md 表格欄位已同步。
> 
> 唯一缺陷（可重現）：
> - scripts/tests/hooks-test.sh｜實作缺陷｜新增 o1 案例的 why 斷言（緊接 `expect deny "ommd 回覆列出 git commit 但未呼叫工具 → block"`）要求阻擋理由含「commit -m」，但 unexecuted-cmd-guard.sh line 30-31 將命令截斷為前 4 個 whitespace-delimited token（`.`[0:4]`，實得「git -C $WT commit」），理由不含「commit -m」；`why`（line 125）以 `grep -qF` 斷言，故該斷言必失，NFAIL>0 後腳本結束碼為 1（line 1069-1072），不符「測試必須全部通過」的 CI 必要規範。（同樣的四 token 截斷也讓既有 line 755 的 why「commit -m」無法達成，預先存在；本 PR 新增的 o1 同樣無法通過，故列為本 PR 缺陷。）修正方向：把新增 o1 的 why 子字串改為「git -C $WT commit」，或放寬截斷；二擇一由 PR 作者在同一分支修正後重推。

## Reply

**coordinator（2027-01-01）：** 已修正並重推 `8719c73e30b3`：text 排在 tool_use 之前、補 allow 案例、id 改讀 `.id`、`guards.md` 註明 ommd 格式。修正前重現 block、修正後放行；`hooks-test.sh` 792／0。

**coordinator（2027-01-01）：** head `8719c73e` 的判定不成立，邏輯未改。`.[0:4]` 只組比對鍵，理由印整行（實跑含 `git -C $WT commit -m x`）；該 head CI `scripts-e2e` PASS（run 52997820905），本機該斷言 PASS。已加註解重推 `5df7ba43ca59` 重審。

**Done：**（coordinator 2027-01-01）判定不成立、邏輯未改；註解版 `5df7ba43c` 重審後 PR #1111 已合併。
