**Task ID:** PR-1131-review
**From:** 推進器（review-start.sh，自動）
**To:** review（非常駐 tab）
**Background:** 任務 D-120 的 PR #1131（swe 分支 `D-120-swe-20262799`）等 review（作者、審查者、合併者分開：你只審，合併由 platform 經腳本或使用者執行）。CI 的 build／test／lint 與 merge-guard 由腳本另外判定。你的判定決定是否合入 main：PASS → platform 以腳本用 merge commit 合併（碰資源類／策略面則改由使用者在 GitHub 合併）；FAIL → 退回該任務在原分支修正後重推。
**PR head：** 385d091203454dec0322ba29636be8628804ffc7
**Scope:** 只審查、只讀。你只有 Read／Grep／Glob 與 Edit（權限只允許 Edit 本單；其他工具與寫入一律被拒、不會詢問）；唯一可寫的是本單最後的 Reply 區。審查資料都在 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/。review tab 不需回報 AGENTS.md hash（非常駐工具角色）。

## 本批任務
| Task ID | 合併單（含驗收條件） | 任務完整 diff（依序讀完） | 新增／刪除行 |
|---|---|---|---|
| D-120 | /home/ubuntu/Workspace/oh-my-moda/handoff/D-120-merge-platform.md | /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/PR.diff | 605／27 |

**Steps:**（每步用真的 tool 呼叫；不載入其他 skill）
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/checks.md 與 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.review/PR-1131/files.txt：記下自動檢查列出的項目與改了哪些檔。
2. Read 上表的 PR 紀錄（swe 寫的說明與驗收條件、REQ 編號）；有 REQ 編號就用 Grep（pattern `REQ-<編號>`，path /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa，files_with_matches）找到檔案後 Read 其功能描述與驗收條件。
3. Read 上表列出的 diff 檔，全部讀完（檔案長就用 offset 分段讀到結尾）。
4. 核對：改動是否符合驗收條件與 REQ；有無明顯正確性 bug（邏輯錯、panic／unwrap 於使用者輸入、錯誤被吞掉）、刪掉既有行為、與任務無關的改動、改 scripts／hooks、備份暫存檔、巢狀重複目錄、crates/ 外不會編譯的 .rs、憑證。不確定是否為缺陷 → 寫進 Reply 的「**備註：**」區並判 PASS，不列 FAIL。以「測試會失敗」作為 FAIL 理由前，先查同一 head 的 CI 結果；CI 已顯示該測試 PASS，則不得以此為 FAIL 理由；CI 尚未跑完則等 CI 結果。
5. 用 Edit 在本單最後一行（Reply 標題行，括號註明判定寫在此行之後）之後寫判定（old_string＝Read 本單取得的最後一行，逐字複製；全檔只有它是完整的標題行）。格式：「**Head：** <PR head 40 位>」下一行「**Review：** PASS」或「**Review：** FAIL」（全單各一行、不放在 ``` 區塊或 > 引用內）；FAIL 時每個有問題的任務一行「- <TaskID>｜實作缺陷｜<理由>」或「- <TaskID>｜需求待釐清｜<理由>」（沒問題的任務不列，摘要寫成一般段落、不用清單符號）；判定標準：只有可重現的缺陷（寫出輸入／狀態→錯誤結果與 file:line）、未達成的驗收條件（引用條文）、安全或資料遺失問題、違反產品原則或 CI 必要規範、會讓流程腳本讀錯的文件內容（例：合併衝突標記）才 FAIL；其餘（文件小錯、設計取捨、既存問題、推測性風險）寫在 Reply 最後的「**備註：**」區（每條一行「- …」，不用 ｜ 格式）並判 PASS。宣稱「缺少／未列」前須 Grep 查證（含交接單與同號的多個 REQ 檔）。。Head 照抄 `385d091203454dec0322ba29636be8628804ffc7`（40 位，不可縮短）。要改判定就 Edit 原有的兩行，不要再加一組。
6. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PR-1131-review.md（offset 用最後 20 行）確認判定格式正確。完成後本輪結束：不 prompt 任何人；推進器讀到判定會自動處理並關本 tab。

## Reply（review 判定寫在此行之後）

**Head：** 385d091203454dec0322ba29636be8628804ffc7
**Review：** FAIL

- D-120｜實作缺陷｜接回功能無法運作且既有續接退步：`IpcServer::bind` 丟掉 listener 後，`serve` 對同一路徑再綁定，必得 Address already in use（commands/background/ipc.rs `bind`／`serve`）；`attach` 移除 `--resume`，已結束或帶 prompt 啟動的工作階段無法續接（attach.rs `run`）；`--bg "<prompt>"` 不進 `background_run`（default.rs:293-302），AC-036-13、14 未達成。其餘缺陷見下方各段。

重現一（伺服器從未運作）：`ommd --bg` 進入 `background_run`，`IpcServer::bind` 建立 socket 檔後，區域變數 `listener` 隨函式返回而丟棄，檔案仍在。`serve` 再呼叫 `UnixListener::bind(&self.path)` 失敗，印出 `Warning: IPC socket bind failed` 後返回。任何終端機都連不上，行程停在等待 prompt。

重現二（第二則訊息起全部失效）：伺服器讀取迴圈的 `local_line` 宣告在迴圈外且不清空（ipc.rs `serve`），`read_line` 為附加寫入。同一連線送 prompt 後再送 approve，第二次解析的是兩行 JSON 相接，回報 `invalid IPC message`，核准永遠收不到（AC-036-15、16）。

重現三（行程仍在時走不到連線）：`attach` 先呼叫 `follow_log(path, || session.is_alive(), …)`（attach.rs `run`），常駐行程不結束，此呼叫不返回，`IpcClient` 不會執行（FR-036-14）。

重現四（既有功能退步）：`ommd --bg "hello"` 的 worker 走 `interactive_loop`，紀錄沒有 `ipc_path`；`ommd attach <ID>` 印 `has no IPC endpoint` 並以 1 結束。原行為是以 `--resume` 續接。違反 FR-036-14「行程已結束時，依 REQ-104 既有做法以同一個對話重新啟動」。此路徑的 `bg_ipc` 為 None，需核准的工具仍直接拒絕（FR-036-12）。

重現五（核准請求遺失、狀態不可見）：核准請求只以 broadcast 送一次，當下無人接回即遺失，之後接回看不到提示（FR-036-14「等待中的提示重新顯示」、AC-036-17），行程持續等待。`status()` 只廣播、不寫紀錄，`prompt_answer.rs` 也沒有設定 `waiting`，`ommd agents` 看不到 `idle`、`waiting (permission prompt)`（FR-036-13、AC-036-13、14）。

安全：`IpcClient::run` 把 `Output.text`、`ApprovalRequest.shown` 原樣印到終端機（ipc.rs `run`），未經 `TerminalFilter`。模型回覆或命令字串含 ESC 序列時，可改寫核准提示的顯示內容，使用者可能核准與畫面不同的命令。

CI 必要規範：`ipc.rs` 使用 `std::os::unix` 與 `tokio::net::UnixListener`，`mod.rs` 的 `pub(crate) mod ipc;` 與 `default.rs` 的引用都沒有 `cfg(unix)`，Windows 無法編譯。

無終端機檢查錯誤：attach.rs 的 `is_terminal` 檢查包在 `!current_dir().is_ok()` 內，一般情況下 `ommd attach <ID> </dev/null` 不會回 FR-036-14 的錯誤文字與結束碼 1（AC-036-22）。

修正方向：依 lead 於 D-120-swe-20262799.md 的裁決，不在本分支續修，等架構師拆批；每批附自己的驗收測試。

**備註：**
- FR-036-16～19（作廢回答、卸離、閒置停止、等待中被結束）未見實作；Reply 只寫 AC-036-13～25 未自動化，未逐項標示未驗證。
- `ipc_socket_path_is_under_store_dir` 依讀碼應會失敗（`extension()` 回傳 `sock`，比對值是 `.sock`；且非 tokio 測試內呼叫 `UnixListener::bind`）。本次讀不到同一 head 的 CI 結果，不列為 FAIL 理由。
- `ipc.rs` 開頭註解的協議格式是扁平欄位，實際 serde 設定 `content = "payload"` 會多一層 `payload`。
- attach.rs 的 `session_folder`、`level`、`confirmed` 在移除子行程後可能已無用途。
