**Task ID:** PR-479-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-134 的 PR #479（swe 分支 `SA-134-swe-20261939`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 6fa1a7478282ecc46ce17b04ff2396753219717f
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-479/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-134 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-134-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-479/PR.diff | 569／7 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-479/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-479/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。有疑義但不確定是缺陷 → 分類寫「需求待釐清」。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）。Head 照抄 `6fa1a7478282ecc46ce17b04ff2396753219717f`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-479-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** 6fa1a7478282ecc46ce17b04ff2396753219717f
**Review：** PASS

SA-134 對照 REQ-125：FR-125-01 三種位址解析在 git_source.rs classify，非法位址先於網路以退出碼 2 拒絕並附格式範例（NFR-125-01）；HTTPS 位址內含帳號／token 時拒絕且不回顯（NFR-125-04）；clone 用 `--` 分隔且 owner／repo／host 拒絕前導 '-'，無參數注入。FR-125-02／03：暫存目錄建在 ~/.ommd/plugins 內，clone 或缺 SKILL.md 失敗時 TempDir drop 清除、exit 1 發生在寫註冊之前，不留半安裝；換版以 rename 原子搬入，失敗還原舊版；成功後走既有 persist_plugin_entry 與 load_plugin_dir，同會話載入。FR-125-04 安裝前印來源（--json 時印到 stderr，不污染 JSON），install 命令沿用 run_install_commands，語意不變。FR-125-05／06：registry source＝位址、update 對 git 來源重新 clone 換版、--json 沿用 InstallJsonReport；整合測試以 insteadOf 改寫到本機 bare repo，不連外網。既有來源（存在的本機路徑、http://、.zip 或非兩段的 https URL、不含 '/' 的 marketplace 名稱）行為保留，與 Lead 裁決一致；AC-125-05 的單段 `repo` 仍走 marketplace 註冊屬 Lead 已裁決範圍。未改 scripts／hooks，無備份檔、憑證或無關改動。非阻擋備註：update_all 遇第一個 git 外掛失敗即 exit 1，後續不再更新；不同 owner 同名 repo 會共用同一註冊名稱（安裝目錄不同）；`git@market` 這類含 git@ 前綴的 marketplace 規格會被判為 SSH 位址而拒絕。以上可另開單處理。
