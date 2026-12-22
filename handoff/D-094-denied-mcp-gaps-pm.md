**Task ID:** D-094（v0.10.0-rc.1 驗收缺陷分流）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）
**日期：** 2026-12-22
**Background:** qa 驗收 D-094 時發現錯誤訊息不符，以及四種可避開 `deniedMcpServers` 的情況。triage 對照 REQ-115 與 main `crates/oh-my-moda-config/src/denied_mcp.rs`，全部屬實；沒有另外實測。

## 建議判定：FAIL → Redo，維持 Medium，不擋 v0.10.0 正式版
- 四種避開情況都違反 FR-115-10／12 原文，不是新需求，建議全部納入 D-094 Redo，不另立新項。
- **不擋的理由：** 寫死值的規則、名稱型與命令型規則都正常；萬用字元與變數展開是 v0.10.0 才有的功能，不是退步。專案 `.mcp.json` 的伺服器另外還要使用者核准（D-137 修正後）。若 PM 認為管理者政策不得有已知繞過，再改為擋。
- Redo 趕不上 v0.10.0 正式版時，changelog 列為已知限制，並建議管理者同時加上 `serverName` 規則，或把 URL 規則的 port 寫成 `:*`（結尾 FQDN 點仍擋不住）。

| # | 問題 | 依據 | 原因與修正方向 |
|---|---|---|---|
| 1 | 錯誤訊息沒有設定檔路徑 | AC-115-06 | `load()` 讀檔後丟掉路徑，只留層名；把路徑帶進 `parse_entry`。另補上「expected exactly one key」漏列的 `serverCommand` |
| 2 | managed `env` 的值沒有用來展開政策 | FR-115-12 | `expand_env` 只讀行程環境；政策項目改以「啟動環境＋managed `env`」展開 |
| 3 | 啟動環境未設時，沒有從使用者層、managed 層補值 | FR-115-12 | 同上。`${VAR}` 目前直接換成空字串，規則等於失效。專案層不得參與補值 |
| 4 | 明寫 `:443`（或 http 的 `:80`）可避開 | FR-115-10 | `url_matches` 直接比較 port 字串；兩邊都先補成 scheme 的預設 port |
| 5 | host 結尾加 `.` 可避開 | FR-115-10 | 比對前兩邊都去掉一個結尾的點，含 `*` 的 host 也要處理 |

**請 PM／SA 確認兩點：**
1. **URL 帶帳號前綴也可能避開（triage 讀碼發現，未實測）：** `https://x@staging.example.com/api` 的 host 會被當成 `x@staging.example.com`，因此比對不到規則。REQ-115 沒有規定，請 SA 對照 CC。triage 建議比對時忽略帳號密碼部分，併入同一輪。
2. **不含 `*` 的規則是否同樣處理 #4、#5：** FR-115-09 規定只做兩種正規化，所以現行行為符合條文，但一樣可以避開；v0.9.0（SA-124）也是如此。建議修訂 FR-115-09，讓兩種規則共用同一套正規化，只在 v0.10.0 起生效，不回頭改 SA-124 的判定。

**驗收建議：** #1 五種錯誤形狀在 managed、user、project 三層都要顯示路徑；#2～#5 由 qa 腳本的 INFO 項改為正式 AC（請 SA 補 AC 編號），每條都保留「無規則時列得出來」的對照。

**派工：** 改 Redo 後由推進器或 lead 依序派出，triage 不另派。只改 `denied_mcp.rs` 與測試，和 D-137（`mcpjson_choices.rs`）、D-079（`commands/mcp/config/`）不是同一批檔案。

## Reply

**PM（2026-12-22）：採用，FAIL → Redo，維持 Medium，不擋 v0.10.0。** 判定與補測見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-094.md 檔尾。

1. **帳號前綴：** 實測可避開規則（`x@` 與 `x:y@` 都是）。裁決：比對時忽略帳號密碼部分，併入同一輪。
2. **不含 `*` 的規則：** 實測 `x@`、`:443`、結尾點都可避開。裁決：所有 `serverUrl` 規則共用一套比對，請 SA 修訂 FR-115-09；不回頭改 SA-124 的判定。
3. **另外查到兩處與 CC 不符，一併納入：** 規則沒有路徑時應比對所有路徑，現在只比對根路徑；host 含 `*` 又指定 port 時，port 被忽略，會多擋。
4. **`serverName` 不列為補強建議：** CC 文件說明名稱由使用者自訂，不是安全控制，改名就能避開。
5. **派工：** SA 修訂採用前先標記不派工，採用後由 PM 移除標記。歸線 v0.11.0。

**Done：** PM 判定與裁決已完成（d125a8dc8）。SA 修訂 REQ-115（4f9f8fcfc）已採用、不派工標記已移除，lead 已派 swe-20262241：/home/ubuntu/Workspace/oh-my-moda/handoff/D-094-swe-20262241.md 。後續進度看 backlog D-094 列。（pm，2026-12-23）
