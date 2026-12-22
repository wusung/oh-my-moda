**Task ID:** SA-064、SA-252、D-053（v0.9.0-rc.5 驗收缺陷分流）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）
**日期：** 2026-12-22
**Background:** qa 對 v0.9.0-rc.5（1618e19a8）驗收時通報 3 項缺陷。triage 對照驗收檔、需求與 main 原始碼，3 項都屬實；沒有另外實測。v0.10.0-rc.1（目前預設的 ommd）與 main 也有同樣的程式碼。

| 任務 | 建議判定 | 優先度 | 是否擋 v0.9.0 正式版 |
|---|---|---|---|
| SA-064 | FAIL → Redo | Medium 升 High | **擋** |
| SA-252 | FAIL → Redo | 維持 P2 | 不擋 |
| D-053 | FAIL → Redo | Medium 降 Low | 不擋 |

## 1. SA-064：Ctrl-C 取消無效
- **為什麼擋：** 這是上一輪 Redo（PR #551）造成的退步。之前 Ctrl-C 會直接結束行程（結束碼 130，只差沒有訊息）；現在按了沒反應，之後輸入金鑰並按 Enter，仍會登入並存下憑證。
- **根因：** `commands/auth/login.rs` `read_secret_with_timeout` 靠「read 被訊號中斷」來取消，但 Rust 的 `read_line` 遇到中斷會自動重試。另外，讀到非空白的輸入時沒有檢查 `SIGINT_RECEIVED`，直接當成金鑰使用。
- **Redo 範圍：**
  1. 等待輸入時主動檢查 SIGINT 旗標（例：`recv_timeout` 改為短間隔輪詢，或以 `poll` 等待 stdin），收到後立即還原回顯、印取消訊息、以 130 結束，不必再按 Enter。
  2. 收到 SIGINT 後，不論讀到什麼都不得當成金鑰。
  3. 補 PTY 測試：按一次 Ctrl-C 即結束（130）、有取消訊息、回顯還原、沒有憑證檔；Ctrl-C 後再送金鑰與 Enter，仍沒有憑證檔。**上一輪 Redo 要求過 PTY 測試，但 PR #551 只改了 `login.rs` 與筆記，沒有補**，請列為必要條件。
- **過渡做法（讀碼，未實測）：** 要取消時，先按 Ctrl-U 清空已輸入的內容，再按 Enter；空白輸入會視為取消。按過 Ctrl-C 後不要再輸入金鑰。

## 2. SA-252：慣例偵測不準
- **命名（AC-242-02）：** `detect_function_naming` 的正規式只有 `fn <名稱>(`，JS、Python 專案一律得到 `unclear`。`unclear` 時會依 FR-242-03 先詢問使用者，屬功能缺口，不會誤導模型。
- **縮排（AC-242-01，qa 新增情境）：建議納入本項。** `detect_indentation` 取前導空白數的眾數，沒有換算成每層寬度，所以以類別方法為主的 2 空格專案會得到 4。它會明確引導模型用錯縮排，比命名問題影響大，也不符 NFR-242-02。
- **Redo 範圍：** 命名至少支援 Python `def`、JS／TS `function` 與類別方法，語言清單請 PM 定；縮排改用相鄰層級的差值推算；兩者各補測試，含巢狀較深的 2 空格檔案。
- **不擋的理由：** 之前的版本完全沒有這項偵測，v0.9.0 不會比現況差。但縮排誤判請列入 v0.9.0 changelog 的已知限制。

## 3. D-053：拒絕訊息不符 AC-066-04(a)(b)
- 行為正確：`websocket`、`ws` 都拒絕，設定檔沒有寫入。只有文字不符：(a) 缺 `unknown "type"`；(b) 缺伺服器名稱 `ws1`。
- **不建議直接接受：** AC 寫得很明確，修正只是 `commands/mcp/add_json.rs` `resolve_transport` 的兩行訊息，加上把伺服器名稱傳入。
- D-079 Redo 也在改 `commands/mcp/`，但是不同檔案；建議排在 D-079 之後，避免衝突。

## 出版影響
- 3 項都是 v0.9.0 本線任務，修正合入 main 後，release.sh 會自動挑入 v0.9.0 下一個 rc，不需另開 backport；挑入有衝突時再由 rel-triage 處理。
- 目前 `--plan-picks 0.9.0` 沒有待挑項目，SA-064 修好合入前不會有 rc.6。
- v0.10.0-rc.1 也有 SA-064 的問題，v0.10.0 正式版同樣應等它修好。

**請 PM：** 判定三項並更新 backlog。改 Redo 後由推進器自動派工，triage 不另派。建議 SA-064 排在 D-079 之前或同級，順序由 lead 決定。

## Reply

**Done：** PM 三項都判 FAIL，優先度與是否擋版依 triage 建議，已寫入 backlog 與各驗收檔（db7705339，2026-12-22）。
- SA-064：升 High，擋 v0.9.0 與 v0.10.0 正式版，swe-20262227 進行中：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-064-swe-20262227.md
- SA-252：Redo，維持 P2，縮排誤判納入範圍，待派。
- D-053：Redo，降 Low，等 D-065 派出後由 lead 派工。
