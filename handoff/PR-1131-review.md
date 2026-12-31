**Task ID:** PR-1131-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-120 的 PR #1131（swe 分支 `D-120-swe-20262799`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** e075a9f794c176c50a2ced614acde5ba0fe7ec4e
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-120 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-120-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/PR.diff | 683／28 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `e075a9f794c176c50a2ced614acde5ba0fe7ec4e`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1131-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）
**Head：** e075a9f794c176c50a2ced614acde5ba0fe7ec4e
**Review：** FAIL
- D-120｜實作缺陷｜背景行程淪為非背景行程：main 啟動即呼叫 take_link()（launch_paths.rs:21；trust.rs:54-60 移除 OMMD_BG_WORKER 並存入 LINK），但 BgIpc::new() 用 std::env::var("OMMD_BG_WORKER").is_ok() 判斷 is_background（PR.diff:351）→ 狀態：背景工作隊程收到需核准的工具呼叫 → 結果：prompt_answer.rs 非 TTY 路徑直接自動拒絕，不透過 IPC 等待 attach 回答，FR-036-12「不得自動核准、自動拒絕或逾時」未達成，AC-036-14/15 無法滿足（與同 PR 已將 record_id 改用 trust::link（default.rs:794）的做法矛盾）。
- D-120｜實作缺陷｜IpcServer 客戶端讀取用單一 local_line 累積 read_line 結果而不清空（PR.diff:444-451）→ 狀態：attach 連續送兩個 prompt → 結果：第二則訊息與第一則串聯後 serde_json 失敗，被靜默捨棄，第二個 prompt 不執行，FR-036-14/15 受損。
- D-120｜實作缺陷｜attach 在建立 IPC 連線前先 follow_log，且行程 is_alive() 時該函式不返回（PR.diff:194-195）→ 狀態：attach 到運行中或待命（idle/waiting）的背景行程 → 結果：attach 永遠卡在 follow_log，走不到 IpcClient 連線，不會接回同一行程，FR-036-14「行程仍在時 attach 連到同一個行程」未達成，AC-036-13/15 無法驗證。
- D-120｜實作缺陷｜單元測試 ipc_socket_path_is_under_store_dir 斷言 server.path().extension() == IPC_SUFFIX（".sock"）（PR.diff:637），但 Path::extension 回傳不含點的 "sock" → 斷言必假 → cargo test 失敗，不滿足 CI 必要規範。
- D-120｜實作缺陷｜ipc.rs 無條件使用 std::os::unix::fs::PermissionsExt（PR.diff:297），且 commands/background/mod.rs 以 pub(crate) mod ipc; 註冊、無 cfg(unix) 保護 → GitHub CI windows-latest 的 windows-build job（.github/workflows/ci.yml:628-633）編譯失敗。

摘要：PR.diff 所修的根因（IpcServer 雙 bind、--bg 含 prompt 不進 background_run、attach 終端檢查提前、resume 子行程缺 trust 旗標、check_session_start 對 --bg 跳過、輸出 tee 進 stdout/stderr）已在頭版 e075a9f794 包含，但上述五項缺陷仍殘留於同一 head；lead 亦已於 2027-01-01 裁決 #1131 不沿用、維持暫緩合併，D-120 拆成 D-120-b*-… 批次重做（D-120-batches-lead.md），接替 PR 開出後由 lead 關閉，不從本分支複製程式。其餘設計層面（核准請求只廣播一次、遲到客戶端收不到；狀態僅廣播不寫紀錄，ommd agents 看不到 idle/waiting；FR-036-16～19 多終端機作廢／卸離／閒置停止／等待中 stop 未實作）歸入後續批次，不列為本次 FAIL 理由。本審查為只讀，未執行 cargo；上述為靜態可複現的程式碼與測試邏輯錯誤，不須等 CI。quick_test.py sa104_background_flow 4/4 未覆蓋上述路徑。自動檢查項目（docs/notes/swe/D-120.md 為唯一 crates/ 外檔、無巢狀重複目錄、無備份暫存檔、無衝突標記、無 scripts／hooks／.claude／.github／AGENTS.md 改動、無資源策略路徑、無憑證）均無誤，但不影響缺陷判定。

**備註：**
- 修正方向：BgIpc::new 改用 trust::link(LinkKind::Worker).is_some()；local_line 每次 read_line 前 clear() 或每圈重新宣告；attach 對 is_running 的行程應先建立 IPC 連線（follow_log 改非阻塞或移至 IPC 連線之後），已結束者才 --resume；ipc.rs 測試改比較 "sock"（不含點）；ipc.rs 加 #[cfg(unix)] 守衛，使 Windows 可編譯。
- 建議：重推前以 quick_test.py check 在 worktree 內驗證編譯，並補 sa104 的 e2e 路徑（核准等待、attach 運行中行程、多 pty 核准作廢）。
