**Task ID:** PR-446-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-261 的 PR #446（swe 分支 `SA-261-swe-20261906`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** cbfaa0469845d202a2bd2efe53b1bc5b83d5eef0
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-446/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-261 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-261-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-446/PR.diff | 668／18 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-446/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-446/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `cbfaa0469845d202a2bd2efe53b1bc5b83d5eef0`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-446-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** cbfaa0469845d202a2bd2efe53b1bc5b83d5eef0
**Review：** PASS

SA-261 對照 REQ-255 全部符合。AC-255-01/02/03：policy::check 規定 root 與中繼都要有 basicConstraints CA:TRUE；帶 keyUsage 須含 keyCertSign；帶 EKU 須含 serverAuth 或 anyEKU。不合格的 root 不放進 RootCertStore。中繼先由 WebPkiServerVerifier 擋掉無 CA 旗標與 EKU 不符者，再用 verify_path 回呼補查 keyUsage。7 個連線測試加 1 個 client 建立測試都對到 AC，突變測試也證明政策確實生效。NFR-255-01：docs/usage.md 已補重新簽發與移除舊副本的步驟。13 處 Client::new／builder 都改走 tls::client_builder()／client()；worktree 用 rg 查過，crates 內沒有其他繞過的地方；移除 `use reqwest::Client` 的 3 個檔案也已沒有 `Client` 殘留引用。client() 的 expect 與原本 Client::new() 失敗即 panic 的行為相同，不涉及使用者輸入。沒有改 scripts／hooks，沒有備份檔、巢狀目錄或憑證。crates 外只改 docs 與 workspace Cargo.toml，都與本任務相關。已知未涵蓋：jsonschema resolve-http 自帶 reqwest，不經本政策，已列入交接單交 lead 裁決，不擋這次合入。
