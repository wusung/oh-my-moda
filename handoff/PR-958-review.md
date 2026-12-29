**Task ID:** PR-958-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 SA-336 的 PR #958（swe 分支 `SA-336-swe-20262585`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 1d946734b1788bf08f1b16ba2b18f1202b657938
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| SA-336 | /home/ubuntu/Workspace/oh-my-moda/handoff/SA-336-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/PR.part-00.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/PR.part-01.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/PR.part-02.diff /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/PR.part-03.diff | 3467／322 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-958/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `1d946734b1788bf08f1b16ba2b18f1202b657938`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-958-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 1d946734b1788bf08f1b16ba2b18f1202b657938
**Review：** PASS

判定摘要：SA-336（PR #958，head 1d946734b）的實作覆蓋合併單宣告的全部內容：bwrap `--unshare-net` 獨立網路命名空間、沙箱內啟動程式以 `SCM_RIGHTS` 傳回 listener 並關閉 C 以外所有 fd（`close_range`，核心不支援則 `/proc/self/fd` 逐一關閉）、手寫 BPF socket 過濾（`AF_UNIX`/`AF_VSOCK`、`io_uring`、x32、i386 `socketcall` 回 `EPERM`，未知架構 fail closed）、`CONNECT` 與 absolute-form proxy（一連線一請求、僅 LDH 名稱、長度 ≤ 253、標頭控制字元 400、回送位址 `::ffff:` 先 canonical、上游 `Proxy-Authorization` 帳密不進錯誤/除錯訊息）、判斷順序 `deniedDomains → allowedDomains → strictAllowlist/allowManagedDomainsOnly → bypassPermissions 放行 → 其餘拒絕`、被擋連線的工具結果說明（去重、最多 5 筆、依原因給建議）、移除命令文字網路檢查與 `socat` 檢查、`ommd sandbox` 顯示新的網路設定、文件與 `docs/notes/swe/SA-336.md` 筆記。所有受影響的呼叫點（`shell_command`、`bash_deny_reason`）已改調；`deny_reason` 與 cli 舊的 `is_domain_allowed` 無懸掛呼叫；無衝突標記、無巢狀重複目錄、無備份/暫存檔、無 scripts／hooks／.claude／.github／AGENTS.md 異動、無資源類／策略面路徑。CI（合併後 HEAD `41f79cb16`）：sa336_ 13、sa093_ 25、sa353_ 18、sandbox 109、agent --lib sandbox 190、placeholder 11、d141_ 10、d196_ 49、d226_ 28、d187_ 26、d235_ 28、d256_ 30、d258_ 20、sa191_ 11、sa317_ 12、sa340_ 29、config --lib sandbox 42，SKIPPED 皆為 0。

**備註：**
- `shell_command` 現在同時需要 `SETTINGS` 與 `MODE` 任務區；`MODE` 由 `sandbox::scope`（block_gate）設定，現有呼叫鏈皆在 scope 內。若日後有直接呼叫 `shell_command` 且不在 scope 內的新路徑，沙箱會被靜默跳過而非回錯，建議新呼叫點改走 scope。
- cli 的 `status_never_shows_proxy_password` 與 proxy 解析測試未加 `#[cfg(target_os = "linux")]`；`describe_proxy` 在非 Linux 回傳預設字串，該測試在非 Linux CI 會失敗，建議補上與 `host_listed_matches_and_wildcard` 相同的 cfg。
- `docs/notes/swe/SA-336.md` 記載 NFR-073-01（每命令額外時間中位數 ≤ 20 ms）尚未量測，由 lead 以 PR CI 執行檔量測後移除「暫緩合併」條目，不影響本單 PASS。
