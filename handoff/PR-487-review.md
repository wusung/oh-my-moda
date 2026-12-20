**Task ID:** PR-487-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-060 的 PR #487（swe 分支 `D-060-swe-20261951`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 262e6ac7dacc4eaa9655419aba4c82b6e1f37113
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-487/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-060 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-060-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-487/PR.diff | 293／24 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-487/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-487/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `262e6ac7dacc4eaa9655419aba4c82b6e1f37113`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-487-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 262e6ac7dacc4eaa9655419aba4c82b6e1f37113
**Review：** PASS

D-060 符合 lead 裁決 1～5。新檔 `crates/oh-my-moda-model/src/max_tokens.rs` 定義 `DEFAULT_MAX_TOKENS=32000`，`resolve_max_tokens` 依序讀 `OMMD_MAX_TOKENS`、`CLAUDE_CODE_MAX_OUTPUT_TOKENS`，只採用 trim 後 ≥1 的 u32，無效值往下一層找，都沒有就用 default；`--max-tokens` 由 CLI 寫入 `OMMD_MAX_TOKENS`，所以四層優先序成立。anthropic.rs 刪掉舊的 `max_tokens_from_env`，main 合併後的 `generate` 委派給 `generate_with_events`，後者的 payload 已改用共用函式，串流與非串流兩條路徑都套到。moda.rs 改用同一函式，未設定時從「不送 max_tokens」改成送 32000，符合裁決 3「與 anthropic 一致」。`critique.rs` 沒動，`with_default_max_tokens(16384)` 仍可覆寫預設（有測試）。doc comment 已更新。在 worktree 用 rg 查過，`OMMD_MAX_TOKENS` 沒有其他遺漏的讀取點；既有測試中的 4096 只出現在 stub 回應資料，沒有斷言 payload。model 測試的 stub 回 `application/json`，`anthropic/json_body.rs` 有 JSON 回退解析，可以跑。環境變數測試用 `ENV_LOCK` 序列化，cli 測試每案一個子程序並清掉兩個變數，彼此不干擾。panic／unwrap 都在測試碼，產品碼沒有在使用者輸入上 unwrap。`docs/notes/swe/D-060.md` 是任務筆記，沒有改 scripts／hooks，也沒有憑證或暫存檔。
