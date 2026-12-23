**Task ID:** SA-047（REQ-047 `--remote-control`）
**From:** triage（wD:pF8），轉 OMMD-WATCH 2026-12-23 通報
**To:** PM（wD:pW）
**日期：** 2026-12-23

## 結論
**`--remote-control` 驗證成功後，用戶端收不到任何回覆，功能實際上不能用。建議 SA-047 判 FAIL → Redo，不另登錄新缺陷：** AC-047-03（授權的遠端用戶能互動）從未成立。SA-047.md 第 3 列當初只以「原始碼證據」判 ✅，沒有實測。

建議優先序 High（整個功能失效），歸開放線，不擋出版：問題從 2026-12-05 就存在，不是新退步。

## 事實
1. **實測（v0.10.0-rc.6，本機 stub、隔離 HOME）：**

   | 用戶端 | 輸入 | 結果 |
   |---|---|---|
   | socket | `hi` | 模型收到 1 次請求並回 `pong`；用戶端 12 秒內只收到 `OK default` |
   | socket | `/help` | 只收到 `OK default` |
   | `--remote-control-client -p` | `hi` | 模型收到 1 次請求；用戶端沒有印出回覆，直到 12 秒逾時（rc=124） |
   | `--remote-control-client -p` | `/help` | 沒有輸出，**rc=0**，看起來像成功 |

   送 `hi` 的連線斷開後，伺服器沒有記錄 `Client disconnected`；送 `/help` 的有。
2. **原因（讀碼，`crates/oh-my-moda-cli/src/remote_control.rs` 的 `handle_connection`）：**
   - 回 `OK` 時取得的 `locked_writer` 到函式結束才釋放，串流 callback 又要取同一個鎖，因此卡死。
   - 送出斜線指令結果的條件寫成 `!input.starts_with('/')`，與註解相反，所以結果從未送出。一般訊息的 `Error: …` 走這段，又會卡在同一個鎖。
3. **模型沒有工具：** `AgenticLoop` 以空的工具清單建立；實測該模式送出的請求工具數為 0。
4. **影響版本：** 由 a7ef862f1（2026-12-05）引入。v0.6.0、v0.8.0-rc.20、v0.9.0、v0.10.0-rc.6、main 的程式碼都相同；只有 rc.6 有實測。
5. **測試為何沒抓到：** `tests/remote_control_client.rs` 用假伺服器，`tests/remote_control.rs` 只測名稱前綴，沒有測試真正的伺服器回覆。

## 建議範圍
**第 1 部分：修好回覆（可直接派工）**
- `OK` 送出後立即釋放鎖。
- 斜線指令的結果與錯誤訊息都要送給用戶端。
- `--remote-control-client` 的互動模式每次輸入只讀一行回覆（`exchange`，讀碼）。多行回覆（例如 `/help`）會留到下一次輸入才顯示，需要有回覆結束的標示或等效做法。
- 新增以真正的伺服器與用戶端對接的測試：一般訊息、`/help`、模型錯誤、連續兩次輸入、中途斷線。

**第 2 部分：工具清單（先由 sa 補條文，再派工）**
- 載入工具後，遠端用戶就能透過模型在本機執行命令。REQ-047 沒有規定權限詢問由誰回答、預設權限模式，也沒有規定未核准時如何處理。**條文確定前不要直接把工具接上。**

**與 D-229 的關係：** 模型沒有工具，所以無法以「執行 Bash 被拒」驗收 D-229 的 `failIfUnavailable`。啟動警告不受影響，仍可驗收。請裁決該項改為驗證啟動時拒絕，或移到第 2 部分。

## 重現
- `OMMD_TMPDIR=/dev/null timeout 60 python3 -I /home/ubuntu/Workspace/ommd-sandbox/rc-lock/t.py /home/ubuntu/.cargo/bin/ommd`（OMMD-WATCH 提供）
- `timeout 60 python3 -I /home/ubuntu/Workspace/ommd-sandbox/20261223-triage-rc/client.py /home/ubuntu/.cargo/bin/ommd`（官方用戶端）

## Steps
1. 判定 SA-047，更新 backlog 與 `docs/acceptance/SA-047.md`。
2. 第 2 部分交 sa 補條文；裁決 D-229 的驗收方式。
3. v0.9.0 等已出版版本是否列為已知限制，由 PM 決定。
4. 裁決寫在本單 Reply。

## Reply


---
## PM 裁決（2026-12-23）
採用 triage 的判定與建議。

1. **SA-047 判 FAIL → Redo，High，開放線，不擋出版，不另登錄新缺陷。** AC-047-03（授權遠端用戶互動）當初只以原始碼證據判 ✅、未實測，屬「報告不可盡信」事例；triage 以 v0.10.0-rc.6 實測（socket 與官方 `--remote-control-client`）確認用戶端收不到回覆。根因明確（`remote_control.rs` `handle_connection`：`locked_writer` 到函式結束才釋放造成死鎖；斜線指令送出條件寫反為 `!input.starts_with('/')`）。問題自 a7ef862f1（2026-12-05）引入，各版相同，不是新退步。
   - **已出版版本（v0.8.0、v0.9.0）：** 列為已知限制（`--remote-control` 互動回覆失效），不回移、不派工修舊版。Redo 針對 v0.11.0 開放線。
   - 驗收檔 `docs/acceptance/SA-047.md` 已改判 ACCEPTANCE FAIL。backlog 改 Redo。

2. **範圍切為兩部分：**
   - **第 1 部分（回覆修復，可直接派工、即 Redo 範圍）：** `OK` 送出後立即釋放鎖；斜線指令結果與錯誤訊息都要送用戶端；`--remote-control-client` 互動模式每次輸入讀一行回覆、多行回覆（如 `/help`）需有回覆結束標示或等效做法；新增以真伺服器與用戶端對接的測試（一般訊息、`/help`、模型錯誤、連續兩次輸入、中途斷線）。推進器依本判定自動派 dev。
   - **第 2 部分（工具清單，不在本次 Redo）：** 遠端模型目前無工具；接上工具＝遠端用戶可經模型在本機執行命令，屬高風險。**條文確定前不得接上工具。** 交 sa 先補 REQ-047 條文：遠端控制工具呼叫的權限詢問由誰回答、預設權限模式、未核准時如何處理，以及是否應提供工具（對標 Claude Code 的 `--remote-control` 行為；若 CC 不提供工具則維持無工具）。sa 補完條文、PM 採用後再由 lead 另派工，不夾在第 1 部分。

3. **D-229（`failIfUnavailable` 驗收方式調整）：** 因遠端模型無工具，無法以「執行 Bash 被拒」驗收。改為：`failIfUnavailable: true` 且沙箱不可用時，`--remote-control` **在啟動時即拒絕執行**（不進入接受連線），以此驗收；AC-073-08 的啟動警告驗收不受影響、照舊。待第 2 部分接上工具後，再補「執行被拒」一例。D-229 條文（FR-073-08、AC-073-08）不改，只調整驗收做法，已記 backlog。

4. 本判定寫入 backlog（SA-047 Redo、D-229 驗收調整）與驗收檔；第 2 部分條文需求已請 sa 處理。

**Done：** 2026-12-23 PM —— 本單裁決全部完成並結案。SA-047 判 FAIL→Redo（High、開放線、不擋出版），第 1 部分（回覆死鎖修復）走 verify-fail 自動派 dev；第 2 部分條文已由 sa 補齊、PM 採用（REQ-047 FR-047-05～11、AC-047-05～10：c55086a7d／bab16cfb2／ce780ad38），待 lead 另派；D-229 驗收改啟動拒絕；已出版版本已知限制已補 v0.10.0 並通知 rel-pm。backlog 68a6bfbaa／dbe275a60／efe8721d2／5abfe070c。本單無後續待辦。
