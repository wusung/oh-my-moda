**Task ID:** PR-1109-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #1109（分支 `pr/hooks-wd-claude`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 693ef1e18d97475496ce60819193cde806776bb4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1109/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1109/PR.diff | 43／4 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1109/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1109/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1109/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `693ef1e18d97475496ce60819193cde806776bb4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1109-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 693ef1e18d97475496ce60819193cde806776bb4
**Review：** PASS

**審查依據：**
1. commit 目的「hook: wD 內的 Claude 工作階段也套用防護」已達成：`lib-hook.sh` `hook_is_agent_session` 新增 `HERDR_WORKSPACE_ID=wD` 且 `HERDR_PANE_ID` 非空且不等 `wD:p12` 即視為 agent 工作階段，與 `guards.md` 說明一致；coordinator pane（wD:p12）仍不受限，wD 以外工作階段不受影響。
2. `herdr-prompt-guard.sh`：swe 用 `claude --model sonnet` 啟動時，`~/.local/state/oh-my-moda/agent-model` 為 `claude-*` 才放行，且採嚴格全段比對（`cd <路徑> &&` 選用、`--dangerously-skip-permissions` 與 `--resume <id>` 選用且順序固定）；`env` 前綴、`--settings`、`--bare` 等仍擋；`swe_nim` 僅在未放行時才判。`【chat 派工】` 至 wD:p12 僅在訊息來源 pane 所屬 tab 為 chat 時放行，否則仍擋（符合 chat 分頁單向規則）。
3. `hooks-test.sh` 新增 25 行斷言，預期與上述行為一致：wD Claude 工作階段 prompt 仍擋（自派）、git-guard 生效、p12 放行、w7 放行；無旗標擋 `claude --model sonnet`，有 `claude-*` 旗標允許，`claude`／`--model opus`／重複 `--model`／`--bare`／`env -u HERDR_PANE_ID`／`&& claude`／`--settings x`／`moda-opus` 皆仍擋；chat 派工允許／非 chat 分頁冒用擋。逐條對過語法與邏輯，無明顯錯誤。
4. `guards.md` 僅一行文件，為同 commit 的 reference 檔，與程式碼行為相符（流程改動有同步更新 reference）。
5. `checks.md`：無衝突標記、無備份／暫存檔、無 crates/ 程式碼、無資源／策略面路徑；列出的 `moda-master-key` 為文件／註記中既有字眼，本 PR 未新增憑證或憑證路徑外洩。

**備註：**
- `&&`／`||` 為 bash 左結合等優先：env 標記命中時直接 `return 0`，第二行 wD 判斷不執行；p12 僅在未設 `ANTHROPIC_BASE_URL`／`OMMD_BASE_URL` 時才放行，與既有行為相同，非本 PR 退化，不列為 FAIL。
- `swe_sonnet_ok` 的 `s=${s%% enter }`、`s=${s%'\n'}` 為無害修飾（命令置換已去除尾行），不影響比對結果。
- 未以「測試會失敗」作為 FAIL 理由：本環境無法查同一 head CI 結果；所有可靜態判斷的斷言已與程式碼逐條對照一致。

判定：PASS → platform 以 merge commit 自動合併（review PASS＋CI；未動 `.claude/settings*.json`，非 user-merge）。
