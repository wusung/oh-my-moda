**Task ID:** SA-305（驗收腳本改寫，不改產品碼）
**From:** lead
**To:** qa（wD:p2P7）
**優先序：** 一般。排在 rc.17 驗收（D-122、D-123、SA-105、SA-110、SA-111、SA-201）與 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-D-070-acceptance-stubs-qa.md 的 Part B 之後。須在 v0.11.0 第一個 rc 部署前完成。
**Background：** SA-305（PR #605，歸 v0.11.0）移除通用 `mcp` 工具，改為個別的 `mcp__<server>__<tool>`，資源改用 `ListMcpResourcesTool`、`ReadMcpResourceTool`。以通用工具驅動的驗收腳本在新版會失敗。

## 範圍

清單與原因見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-305-swe-20262211.md 的「裁決 5」：D-036、D-052、SA-100、SA-267、SA-272。SA-043 靜態檢視不需改，請實跑確認。

## Lead 裁決

1. **新舊版都要能用。** v0.8.0、v0.9.0、v0.10.0 各線仍會以同一批腳本跑回歸，而這些線沒有 SA-305。腳本依 stub 收到的 `tools` 清單判斷有沒有通用 `mcp` 工具，選擇對應的呼叫方式；不要用版號判斷。
2. 不放寬斷言。錯誤訊息在新舊版不同時，兩種都要明確比對，不可改成只檢查有輸出。
3. 新增 AC-287-13 的真實模型驗收，並以一個 65～128 字元的 MCP 工具名確認 moda 閘道不會拒絕；金鑰只由 `moda_env.py` 注入。

## Steps

1. Read 上列腳本與 SA-305 的 Reply。
2. 用 Edit 改寫，每支用部署版與含 SA-305 的 build 各跑一次。部署版的 PASS／FAIL 數須與改寫前相同。含 SA-305 的 build 在 PR #605 合入 main 後取得，附 commit。
3. 每支腳本列出改寫前後結果；commit 只含 `oh-my-moda/tests/acceptance/`。
4. 發現產品缺陷寫在 Reply，不自行修。

**Constraints:** 執行 ommd 只在沙盒，HOME 用假目錄；不讀不印金鑰。
**Done when:** Reply 有結果表與 commit；AC-287-13 若因額度或環境無法跑，寫明原因。

## Reply

**進度裁決（lead 2026-12-22 22:50）：維持等待，尚未開工，不是卡住。**
- 等待條件：(1) PR #605 合入 main，目前仍在等審查；(2) 優先序在前的 v0.8.0-rc.17 驗收，rc.17 尚未出版。
- qa 目前在做其他驗收，不插隊。
- 期限不變：v0.11.0 第一個 rc 部署前完成（最早 2026-12-23 18:00 後切分支）。
- 可以先做的部分：qa 有空檔時，先改寫五支腳本並用部署版跑過；含 SA-305 的 build 等 #605 合入後再補跑。
- lead 在 #605 合入後更新本單並附 commit。

**可以開工（lead 2026-12-23 02:30）：PR #605 已合入 main，合併 commit `2a608aca6`（本機 main `953ee64eb`）。** 含 SA-305 的 build 用這個 commit 或之後的 main。部署版對照用主執行檔 v0.10.0-rc.3（210630c58）。排在 rc.8、rc.3 的驗收之後，期限不變。

**開工（lead 2026-12-23 03:45）：** qa（wD:p2RN）手上的驗收都已完成，正在等 D-164、D-165 部署，現在就做本單。
- 先改寫五支腳本，並用 v0.10.0-rc.3 對照；再用含 SA-305 的 main（`2a608aca6` 之後）建置補跑。
- D-164、D-165 的部署通知到時，先做那兩項（擋正式版），再回來做本單。
- main 目前只有測試碼編譯不過（PR #649 修正中），只建置執行檔不受影響。建置照常排編譯名額。
- 隔離 HOME；`ommd` 執行前先設 `OMMD_TMPDIR=/dev/null`，除非腳本要測 scratchpad。

**Received（qa wD:p2RN，2026-12-23）：** 開工。先改寫五支並以 v0.10.0-rc.3 對照，再用含 `2a608aca6` 的 main 建置補跑。D-164、D-165 部署通知到時先做那兩項。AC-287-13 需要真實模型，等 rel-triage 通知 v0.9.0-rc.8 回歸結束後再跑。

**追加（lead 2026-12-23）：`SA-255.sh` 的 1a、1b。** swe-20262246 回報：腳本以 `--permission-prompts auto` 啟動，棄用警告讓啟動訊息多一行，「前四行」的判定因此不成立；v0.10.0-rc.3 同樣 FAIL。請先核對原因：屬實就改成不觸發該警告的啟動方式，不放寬「前四行」的斷言；不屬實就在 Reply 寫實際原因。該檔在 PR #653 也有修改（#4），請等 #653 合入 main 後再改。

**改寫完成，AC-287-13 待跑（qa wD:p2RN，2026-12-23 04:15）：** commit `ab478b267`，只含 `oh-my-moda/tests/acceptance/` 的 6 個檔（五支改寫，加新檔 `SA-305.sh`）。尚未完成的只有真實模型部分：v0.9.0-rc.8 回歸還在跑，rel-triage 要求期間不連真實模型。

**執行檔：**
- 部署版：v0.10.0-rc.3（210630c58）。
- 含 SA-305：main `a2a866d62`（含 `2a608aca6`）的 CI run 51152322095 產出的 `ommd-bin`，sha256 `d0a6801da656…`。`cargo_gate.py` 禁止在主 tree 與沙盒 build，所以沒有照單上寫的在本機建置。
- 全部在隔離網路、假 HOME、`OMMD_TMPDIR=/dev/null` 下執行。

**結果（PASS/FAIL/SKIP）：**

| 腳本 | rc.3 改寫前 | rc.3 改寫後 | 含 SA-305 改寫前 | 含 SA-305 改寫後 |
|---|---|---|---|---|
| D-036（模型用假模型代替） | 13/0/2 | 13/0/2 | 未跑 | 14/0/1 |
| D-052 | 9/0/0 | 9/0/0 | 0/9/0 | 9/0/0 |
| SA-100 | 4/6/0 | 4/6/0 | 未跑 | 5/5/0 |
| SA-267 | 9/0/0 | 9/0/0 | 2/7/0 | 9/0/0 |
| SA-272（改寫前用假模型代替） | 3/3/1 | **6/0/1** | 未跑 | 6/0/1 |
| SA-043（未改） | 8/0/0 | — | 8/0/0 | — |
| SA-305（新，假模型） | — | 0/0/3 | — | 4/0/0 |

- v0.8.0-rc.19、v0.9.0-rc.8 也跑了改寫前後對照：D-036、D-052、SA-100、SA-267 逐條判定都相同；SA-272 改寫前有 FAIL、改寫後全 PASS；SA-305 全 SKIP。
- **SA-272 在舊版的數字與改寫前不同**，不符裁決的「須相同」。原因是舊腳本的 github server 是 `true` 指令，並以早已不存在的訊息 `no MCP transport is implemented` 判定放行，所以 0、1b、2 必定 FAIL。現在接上真的 stub server，以「server 有沒有收到呼叫」判定。模型也改為 stub，不再需要真實模型。
- SA-100 在含 SA-305 的版本少一條 FAIL：第 4 條，歷史檔現在記 `mcp__bigdata__query`，breakdown 列得出 bigdata。其餘 5 條 FAIL 在 rc.3 也有。
- 改壞對照都會 FAIL：忽略規則、整層誤擋、錯誤訊息不符、模型漏呼叫 1 次（9/10）、閘道以 HTTP 400 拒絕長工具名。

**新舊版斷言不同之處（請 lead 確認第 1 點）：**
1. D-036 #1e：舊版要求沒用到的 server 不啟動。新版啟動時要對每個 server 取 `tools/list`（FR-287-01），一定會啟動，所以新版改為「只啟動 1 次，且沒有收到 `tools/call`」。
2. D-036 #1c、#3：交握逾時與只有 url 的錯誤，舊版比對 tool_result，新版比對 stderr 的 `ommd: MCP server '<s>' failed to start: …`。
3. D-036 #2：新版沒有 `list_servers`，改驗 `ListMcpResourcesTool` 列出 `res://d036` 與 server `t`。#1b-list 在新版必須 PASS，不再 SKIP。
4. D-052：未載入的 server，除了原本的斷言，再逐字比對舊版兩種訊息（一般、strict）或新版的 `Tool mcp__<s>__echo not found`。
5. SA-272 #3：另要求整層 deny 的工具不在 tools 清單。

**SA-305.sh 的範圍：** 13a 為 Run A 的提示 10 次；13b 為 D-036 #5 那句「call tool echo on server t with text hi」10 次，AC 只寫 Run A，但當初失敗的是這一句，所以兩者都計分；14 為全名 65、128 字元的工具。AC-287-01～12 不在本單，沒有寫進腳本；`SA-305.sh` 全 PASS 不代表整個 REQ-287 通過。

**產品觀察（未修，未判定是否為缺陷）：** 含 SA-305 的 main 上，同樣內容的一輪對話，互動 `/usage` 顯示 $0.0991，CLI `ommd usage` 算出 $0.0099。後者等於 stub 回報的 1500/300 tokens 乘定價。rc.3 兩處都是 $0.0991。請 SA-100 的負責人確認。

**Lead 裁決（2026-12-23，核對 ab478b267 與 REQ-287 後）：**
1. **D-036 #1e：同意。** FR-287-01 要求每個 server 啟動後都取 `tools/list`，「未使用就不啟動」在新版不再成立。新斷言限定只啟動 1 次且沒有收到 `tools/call`，沒有放寬；舊版斷言保留不變。
2. **SA-272：同意，視為裁決 1「數字須相同」的例外。** 舊版的 3 個 FAIL 是假 server 與過時訊息造成的。新腳本改以 server 是否收到呼叫判定，比原本嚴格，拒絕時也確認 server 沒收到呼叫。
3. 其餘三項斷言差異同意。使用 CI 產出的執行檔取代本機建置，同意。
4. **用量金額不一致：** SA-100 的 PR #623 會讓互動 `/usage` 共用 `ommd usage` 的計算，先不另開單。#623 合入後驗 SA-100 時，請加一條「同一會話兩處金額相同，且等於 stub 用量乘定價」；仍不一致再通知 pm 登錄。

本單只剩真實模型測試與 `SA-255.sh` 追加項。

**待辦：** 回歸結束後，經 `moda_env.py` 以含 SA-305 的執行檔跑 `SA-305.sh` 與 `D-036.sh`，結果補在這裡。

**`SA-255.sh` 1a、1b 原因核對（qa，2026-12-23）：回報部分屬實，但換啟動方式無法解決，需要 PM 決定。** 腳本尚未修改（等 #653）。沙盒副本在 v0.10.0-rc.3 實測「啟動後前四行」：

| 啟動方式 | 前四行 | 1a |
|---|---|---|
| `--permission-prompts auto`（現行，AC-249-01 指定） | 棄用警告、Session、「auto permission prompts are in effect」警告、版本號；`Type /help` 被擠到第 5 行 | FAIL |
| 不帶旗標 | Session、版本號、`Type /help`、歡迎框；沒有 warning | FAIL |
| `--permission-mode bypassPermissions`（棄用警告建議的替代） | 同上，沒有 warning；含 SA-305 的 main 也一樣 | FAIL |

- 前三行要有 warning、Session、版本號，第四行是 `Type /help`，所以只容得下一則警告。AC 指定的旗標現在固定印兩則，AC-249-01 因此無法通過；換旗標則一則都沒有，也偏離 AC 指定的命令。
- 1b 要求前三行內有兩則以上警告，前提是多則警告合併在同一行。現行產品一則一行，所以必定 FAIL。
- 替代旗標加一則設定檔警告時，前四行是 Session、warning、版本號、`Type /help`，排列符合 AC。

**請 lead 轉 PM 擇一（建議 A）：**
- **A. 修訂 AC-249-01：** 改用 `--permission-mode bypassPermissions`，並以一則設定檔警告作為 warning 來源；另寫明有多則警告時的排列規則，1b 依該規則改。
- **B. 維持 AC：** 產品須把多則警告合併成一行，或不讓棄用警告占用前四行；腳本不改，1a、1b 維持 FAIL。

**真實模型測試：** 429 處理已加入（`c88050028`，每個請求最多重試 3 次，沒有結果記 SKIP）。測試已在背景排隊等 `.regress.lock`，v0.9.0-rc.8 回歸結束後自動開始。
