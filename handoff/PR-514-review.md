**Task ID:** PR-514-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-060 的 PR #514（swe 分支 `D-060-swe-20262003`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 507a56fa1bf508ec469bb0621d8f83a31f448d9d
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-514/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-060 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-060-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-514/PR.diff | 619／82 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-514/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-514/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `507a56fa1bf508ec469bb0621d8f83a31f448d9d`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-514-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 507a56fa1bf508ec469bb0621d8f83a31f448d9d
**Review：** PASS

D-060 改動逐條對照 backlog 第 365 列 Lead 裁決 (a)～(d)，全部符合。(a) 新增 `model_limits.rs`：同一個 models 端點在程序內只抓一次並快取（`tokio::sync::OnceCell`，以 URL 為 key），逾時 5 秒；失敗、非 2xx、格式不符都當成清單沒有上限。欄位優先序為 `max_output_tokens` > `max_tokens`、`context_window` > `max_input_tokens`。`list_models()` 簽名沒改，`models_url` 抽成共用函式，行為與原本相同。(b) `resolve_max_tokens` 遇到明確設定（`OMMD_MAX_TOKENS` > `CLAUDE_CODE_MAX_OUTPUT_TOKENS`）就照用、不夾；沒有明確設定時，`default_from_limits` 依 lead 修正後的公式計算：有輸出上限取 min(上限, context)，只有 context 取 min(32000, context/2)，兩者都沒有取 32000。anthropic（`generate_with_events`，用 `get_api_key()` 解析後的金鑰）與 moda 兩條路徑都呼叫這個函式。(c) `with_default_max_tokens` 改為 `fixed_max_tokens: Some(n)`，走 `fixed_default_max_tokens`，只認 `OMMD_MAX_TOKENS`（含 `--max-tokens`），不讀 CC 變數、不抓清單，critique 恢復 rc.11 行為；`with_model` 會一起帶過去。(d) model crate 的 stub 測試涵蓋 anthropic 與 moda 兩條路徑的 1b（8192）、1c（context 8000 → 4000）、無上限 → 32000、明確設定不夾，以及 5c（critique＋CC 變數 → 16384、OMMD 優先）。CLI 測試另外涵蓋不帶 `--model` 的 1b，以及 critique 的 5c。其餘 20 多個測試檔只改 stub：對 `GET ` 回 404、不佔腳本回覆，連線數上限隨之調高，斷言語意沒變。d033／d048／d049 改用固定預設，避免多出 GET 請求，與這些測試的原意一致。沒有改 scripts／hooks、沒有憑證、沒有備份檔、沒有與任務無關的改動；`docs/notes/swe/D-060.md` 是 swe 筆記，與任務相關。小註（不影響判定）：d057 stub 用 `peek` 4 bytes 判斷 GET，理論上可能因為請求只到一部分而誤判；swe 回報 d057 連跑 3 次皆通過，風險低。
