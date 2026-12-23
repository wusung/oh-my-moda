**Task ID:** PR-532-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** coordinator 的基礎設施 PR #532（分支 `pr/ci-result-nextest-parse`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回 coordinator 修正後重推。
**PR head：** 9a2cbf23d3caf2d6b4bb8d24edae70690d798358
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-532/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| —（pr/* 沒有任務） | — | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-532/PR.diff | 531／1 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-532/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-532/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-532/files.txt 的 commit 清單，記下本 PR 宣稱要做的事；需要時 Read repo 內相關的 reference 檔（/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/）。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否達成 commit 宣稱的目的；有無明顯正確性 bug（邏輯錯、錯誤被吞掉、引號／跳脫錯誤）、刪掉既有行為、無關改動、繞過防護（hooks、git-guard、merge-guard、權限設定）、憑證或憑證路徑外洩、流程改動未同步更新 reference 檔、備份暫存檔。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個問題一行「- <檔案>｜實作缺陷｜<理由>」或「- <檔案>｜需求待釐清｜<理由>」（沒問題的不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `9a2cbf23d3caf2d6b4bb8d24edae70690d798358`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-532-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 9a2cbf23d3caf2d6b4bb8d24edae70690d798358
**Review：** PASS

ci-result.sh：在解析 cargo test log 前，將 gh 回傳整個 job log、步驟欄一律「UNKNOWN STEP」的情況，先經 scripts/py/ci_log_parse.py 正規化；把 ommd-ci: nextest～ommd-ci: end 間的標記段改回「cargo test」，其餘（cargo build 輸出、doctest 段、之後 grep 步驟重印的 FAIL 行）保持 UNKNOWN STEP 不被 parse_log 撈取，避免誤判「測試編譯失敗？」或重複計算。python3 -I 僅用標準庫、非 UTF-8 位元組以 surrogateescape 原樣保留；腳本失敗時 lg 不覆寫，退化為舊行為，不會誤判為 PASS。
ci_log_parse.py：已逐條推敲 normalize 的 BOM/時間戳剝離、已有 cargo test 步驟則原樣輸出、無標記時全部 UNKNOWN STEP 重標、有標記時僅標記段（含 end 行）重標，與 parse_log 的 ommd-ci: nextest／(doctest|end) 分段邏輯相容。
測試：ci-result-test.sh 新增 14c 三組情境（真 log 節錄 50623227639 → tests=5 且無 ABORT；基準 50623906373 → NOREGRESS known=5；PR log 多一個失敗 → 僅 NEWFAIL 新增的 d061_new::brand_new），並把 ci_log_parse.py 一併複製進測試 repo；test_ci_log_parse.py 加 4 個 unit test 覆蓋已知步驟不動、標記段限定、無標記全重標、真 fixture 行數與 5 個失敗；兩個 fixture 皆為 2026-12-20 真 run 節錄，內容與 commit 訊息所指 PR #505/PR #522 基準一致。
未見正確性 bug、既有行為刪除、無關改動、防護繞過、憑證外洩、backup/暫存檔或衝突標記；scripts/py/pr_policy.py 未動，無資源類／策略面變更；lifecycle.md 僅泛指 ci-result.sh，無需同步 reference。
