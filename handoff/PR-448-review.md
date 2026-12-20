**Task ID:** PR-448-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-060 的 PR #448（swe 分支 `SA-060-swe-20261909`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 480afe91e00dc66900a9176458637b6404dbf1e4
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-448/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-060 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-060-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-448/PR.diff | 935／35 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-448/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-448/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `480afe91e00dc66900a9176458637b6404dbf1e4`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-448-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 480afe91e00dc66900a9176458637b6404dbf1e4
**Review：** PASS

SA-060 依修訂後 REQ-060（AC-060-01～13、Lead OQ-3）實作 `ommd ultrareview`：CLI 子命令依字母序登記於 Todo 與 Vim 之間、專屬 clap Args（[target]／--json／--post／--no-post／--timeout 預設 45 且 ≥1／--trust-workspace），審查邏輯放 agent crate 的 `code_review::ultra`（符合 NFR-060-02）。`level::ultra_plan()` 為 4 審查（correctness／security／conventions／tests-regression）＋verify、max_findings=None、show_minor=true，符合 FR-060-03／FR-060-11。target：純數字或 #數字 → `target::classify` 走 gh/glab pr diff，失敗即報錯不退回審 checked-out 分支；其他字串先 `rev_exists` 再審 `<base>...HEAD`（merge-base 語意），未給 → DefaultBranch，符合 FR-060-04。`tokio::time::timeout` 包住 join_all 的 4 審查與驗證，逾時丟棄 future 並回 Timeout 錯誤（FR-060-08）；成功數 <2 回 TooFewReviewers 且不跑驗證，≥2 時在文字與 JSON failed_agents 註明（FR-060-12）。--post 先檢查 PR target，以 gh pr comment／glab mr note 發一則留言，透過 Command 傳參、無 shell 注入（FR-060-07）。非 TTY 且未信任時報錯，不會卡在等待輸入（FR-060-09）。engine 拆出 `run_reviewers`／`verify_findings`，`run_review` 任一代理失敗仍回錯，/code-review 既有語意不變；`/code-review ultra` 改接本機審查，併用 --comment／--fix／--include-*／--max-findings 時明確報錯，符合 REQ-276 FR-276-12（OQ-2）。每條 AC 都有對應測試（agent 整合測試＋CLI 黑箱 `CARGO_BIN_EXE_ommd`＋本機假端點）。crates/ 外只改 docs/notes/swe/SA-060.md，屬任務紀錄；沒有改 scripts／hooks，沒有暫存檔或憑證。非阻擋 nit：`ua.timeout * 60` 在極大值時 debug 會溢位 panic，可改 `saturating_mul`；AC-060-09 的約 1 分鐘實際時長留給 qa 黑箱實測。
