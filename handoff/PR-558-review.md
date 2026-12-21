**Task ID:** PR-558-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-094 的 PR #558（swe 分支 `D-094-swe-20262116`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 7684ea98ee474e162b6a03d077184ba3ca40ff10
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-558/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-094 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-094-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-558/PR.diff | 317／47 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-558/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-558/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `7684ea98ee474e162b6a03d077184ba3ca40ff10`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-558-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 7684ea98ee474e162b6a03d077184ba3ca40ff10
**Review：** FAIL
- D-094｜實作缺陷｜serverUrl `*` 萬用字元不符合 AC-115-07／FR-115-10：`url_matches` 的 scheme 用 `eq_ignore_ascii_case` 做精確比對，`*://staging.example.com:*/*` 永遠不會命中任何實際 scheme；port 段的 `*` 被 `split_url` 併入 host（非純數字），`host:*` 的 host glob 與實際主機名不匹配，「host 含 `*` 時比對所有 port」失效。AC-115-07 第三例（`*://staging.example.com:*/*` 下的兩台 staging server 皆應隱藏）不通過。
- D-094｜實作缺陷｜FR-115-12／AC-115-09 規定 `${VAR}`／`${VAR:-default}` 要在「政策項目與 server 設定值兩邊」展開，但 `hidden_reason` 與 `url_matches` 僅展開政策項目（pattern），server 的實際 url/command（候選值）不展開；policy `["${HOME}/bin/server"]` 不會隱藏 `.mcp.json` 中寫 `["${HOME}/bin/server"]` 的 stdio server，違反 AC-115-09 第一例。

serverCommand 精確比對、serverName、一般 URL 比對與正規化、載入形狀錯誤回報（AC-115-06）、兩 CLI 呼叫端已傳入完整命令陣列、4 個新增單元測試，這些部分符合驗收條件；上述兩處缺陷需先在原分支修正、補上 `*://` 與 `host:*` 的測試，並以 `cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast` 驗證後再重送審查。
