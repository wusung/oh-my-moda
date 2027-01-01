**Task ID:** PR-1199-review-fail
**From:** pr-merge.sh（自動產生）
**To:** PM（wD:pW）
**Assignee:** PM 裁決；需求面問題由 PM 協同 SA（wD:p18）釐清
**Background:** 分支 `D-393-swe-20262842` 的 PR #1199（https://github.com/wusung/oh-my-moda/pull/1199）不合併；main 沒有變動。各 head 的退回原因見下方各段（每段只對該 head 有效）。
**Steps:**
1. Read 最新一段的意見；需要時 `git -C /home/ubuntu/Workspace/oh-my-moda diff main...D-393-swe-20262842` 看改動；需求面 Read 該任務的 REQ（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/）。
2. 對該段的 head 裁決：**修正** → 以 Write／Edit 工具寫（或在檔尾追加）/home/ubuntu/Workspace/oh-my-moda/handoff/D-393-verify-fail.md（意見、建議修正點、`**分類：** 實作缺陷` 或 `**分類：** 需求待釐清`），推進器依分類開 swe 在原分支修、重推後重新 review；**放行** → 在 Reply 寫一行 `**放行：** <該段的 head 40 位>`：此 head 不再因 Request changes、使用者的 label review-fail 或 review 清單無法採用而退回（清單無法採用時視同 review PASS），照常走分級、CI、合併；**撤下** → 改 backlog 狀態並寫理由，請使用者在 GitHub 關閉 PR，把 /home/ubuntu/Workspace/oh-my-moda/handoff/D-393-merge-platform.md 移到 /home/ubuntu/Workspace/oh-my-moda/handoff/archive/。
3. 在本單最後的 Reply 區寫裁決與理由，最後一行寫 `**裁決完成：** <該段的 head 40 位> <日期時間>`（推進器看到該 head 的這行才停止通知）。

## 退回（head 7916aca27a8160712b0e231f417d104741f73dd2）：review agent FAIL（清單有 3 行無法解析）

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [review agent 判定（handoff/PR-1199-review.md）]
> 
> **Head：** 7916aca27a8160712b0e231f417d104741f73dd2
> **Review：** FAIL
> - D-393｜實作缺陷｜參數名稱錯誤：REQ-250 §5.5.1 與 AC-250-06-02 定義 Grep 布林參數為 `-i`，實作卻為 `case_insensitive`，傳入 `-i` 會被忽略（`-i` 不在 input_schema，`additionalProperties: false` 會拒絕），AC-250-06-02 未如規格達成（grep.rs input_schema 欄位宣告與參數解析，PR.diff 新增段；套用後約 grep.rs:105-112、131-136、141-144）。
> - D-393｜實作缺陷｜截斷誤報：search_bytes 在比對前即以 `matches.len() >= head_limit` 提前回 true；輸入「剛好 head_limit 筆比對，其後僅不符行」時仍附 `[Showing results with pagination = limit: N]`，誤導模型認為還有結果，且截斷提示未說明以 offset 取得其餘（grep.rs search_bytes，套用後約 grep.rs:240-241；D-393-lead.md 裁決 2）。
> - D-393｜實作缺陷｜PR 1 範圍未完成：缺 offset、-A/-B/-C/context、-n、-o、multiline，缺 HiddenPaths/讀取圍檔下的上下文行與 multiline 測試各一，未將新欄位登記 oh-my-moda-config/src/permission_rules/param.rs（已確認無 head_limit/case_insensitive 註記），亦無使用說明（D-393-lead.md 缺項 2、3、6 與步驟 2/4；merge-platform 同為「暫緩合併：PR 1 範圍未完成」）。
> 
> 備註：
> - AC-250-06-01（head_limit 上限 + 行號）機制本身正確；4 支新測試（head_limit=10、case_insensitive、head_limit=0 不限、預設 250）邏輯正確；lead 註記 quick_test grep lib 18 passed、module_lint OK（CI run 53065328941；本審查為靜態審閱，未自行執行 CI）。
> - diff 只動 3 檔（docs/notes/swe/D-393.md、grep.rs、grep/tests.rs），無 scripts/ hooks/ .claude/ .github/ AGENTS.md 變動，無憑證、無合併衝突標記、無巢狀重複目錄、無備份暫存檔。
> - 本單為唯讀審查，不執行合併；退回後由 lead 在原分支 D-393-swe-20262842 補齊並重推，解除暫緩亦由 lead 處理。

## Reply

### PM 裁決（2027-01-01 09:30）：修正

**裁決：** 修正。改寫 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-393-verify-fail.md`，`**分類：** 實作缺陷`。

**理由：** 審查退回的 3 項意見（參數名稱錯誤 `case_insensitive` vs `-i`；截斷誤報與提示未說明 offset；PR 1 範圍未完成缺 offset/-A/-B/-C/context/-n/-o/multiline 與測試、param.rs 欄位登記、使用說明）皆屬實作缺陷，可在原分支 `D-393-swe-20262842`（head `7916aca27a8160712b0e231f417d104741f73dd2`）補齊後重推。非需求面問題，無需協同 SA 釐清；不撤下 PR，不改 backlog 狀態。重推與解除暫緩由 lead 處理，不執行 `task_pr.py`。

**裁決完成：** 7916aca27a8160712b0e231f417d104741f73dd2 2027-01-01 09:30
