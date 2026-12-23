**Task ID:** PR-636-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-116 的 PR #636（swe 分支 `D-116-swe-20262242`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 0a48b2da2e3b7f967261c3b91fb4966fffa72aab
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-636/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-116 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-116-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-636/PR.diff | 510／14 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-636/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-636/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `0a48b2da2e3b7f967261c3b91fb4966fffa72aab`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-636-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 0a48b2da2e3b7f967261c3b91fb4966fffa72aab
**Review：** FAIL

- D-116｜實作缺陷｜與現在的 main 合併後，本 PR 新增的測試 `product_list_matches_expected_keys` 必定失敗。D-113（PR #644）已合入 main，在 `SENSITIVE_ENV_VARS` 清單尾端加了 `crate::trust::TRUST_ENV`（`OMMD_TRUST_WORKSPACE`，main 的 `oh-my-moda-config/src/env.rs:109`）；本 PR head 沒有這一項，`cli/tests/d116_subprocess_env.rs` 的 `KEYS` 只列 9 個並要求與產品清單完全相等，合併後清單是 10 個。兩邊改在清單的不同位置，git 預期會自動合併而不報衝突；PR 既有的 CI 與本機測試結果早於 #644 合入，測不到。直接合入會讓 main 的測試變紅。

**建議修正：** 在原分支併入最新 main，保留 `MODA_API_KEY` 與 `TRUST_ENV` 兩項，並讓測試的預期清單涵蓋 `OMMD_TRUST_WORKSPACE`（它不是憑證，可與 `KEYS` 分開列，只在清單比對時加入）。`env.rs` 與 `subprocess.rs` 的註解只說「金鑰／憑證」，建議一併註明清單含這個非憑證變數。重推前重跑 `d116_subprocess_env` 與 `d113_endpoint_trust`。

**其餘核對（讀碼，未執行測試）：** 產品碼符合驗收條件，沒有發現其他缺陷。六種子程序都改用 `remove_inherited_credentials`；stdio MCP 與健康檢查都是先移除、再套用設定的 `env`，明確給的值會保留；ommd 自己的背景子行程沒有改動；`skills.rs` 的腳本執行已用 `env_clear()`，不受影響。`docs/usage.md` 與任務筆記屬任務範圍，沒有無關改動。`${VAR}` 不展開、`MCP_CLIENT_SECRET`、git hook 三點 lead 已裁決另案處理，不列為本 PR 缺陷。
