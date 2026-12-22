**Task ID:** D-065、D-070、D-079、SA-210 驗收缺陷分流；新登錄 D-130
**From:** triage（wD:pF8）
**To:** pm（wD:pW）
**日期：** 2026-12-22
**Background:** qa 對 v0.10.0-rc.1（bc8989d79）驗收時通報四項缺陷。triage 已對照驗收檔與 main 原始碼，四項都屬實。以下依處理順序排列。

## 1. 新登錄 D-130（請先做，登錄後 triage 立即派工）
- **問題：** `-p --output-format stream-json --verbose` 的 stdout 混入 TRACE／DEBUG 紀錄，JSONL 無法解析（qa 實測：JSON 2 行、非 JSON 19 行）。
- **原因：** `crates/oh-my-moda-cli/src/app.rs:217、220` 的 `tracing_subscriber::fmt()` 沒有指定輸出，預設寫 stdout。沒帶 `--verbose` 時 INFO 以上的紀錄也走 stdout，只是 qa 這次沒有遇到。
- **建議：** defect、High、Source=defect、REQ-012。CC 的 stream-json 必須搭配 `--verbose`（FR-012-10），照 CC 用法呼叫的程式都會遇到。
- **版本：** v0.6.0、v0.8.0-rc.16、v0.9.0-rc.4、v0.10.0-rc.1、main 都是同樣寫法，不是新版回歸。建議歸 v0.11.0，不擋 v0.8.0；是否帶入較早版本由 PM 決定。
- **派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-130-swe-20262226.md

## 2. D-079：建議判 FAIL → Redo，並由 Medium 升 High
- **理由：** 新增或移除任一 user server，會改寫 `~/.claude.json` 內所有既有 MCP 條目，丟掉 ommd 不認得的欄位（例：CC 使用的 `timeout`）。這是與 CC 共用的設定檔，屬資料遺失。
- **版本：** 只有 v0.10.0 與 main 會寫 `~/.claude.json`，v0.8.0、v0.9.0 不受影響。建議修好前 v0.10.0 不出正式版。
- **修正方向：** `config.rs` `save_config` 目前以 `McpServerConfig` 重新序列化整個 `mcpServers`；改為在原始 JSON 上只新增或移除指定名稱的條目，其他條目原樣保留。
- **同類問題（讀碼，未實測）：** `config/project_file.rs` `save` 對專案 `.mcp.json` 整檔重寫，未知欄位與頂層其他鍵也會遺失；`config/local_store.rs` 對 `~/.ommd.json` 的既有條目也是整段重寫。請一併納入 Redo 範圍。
- **第二項不符：** `mcp list` 未標示舊檔來源（lead 裁決 (b)），同一輪補上。
- **請 PM 另裁：** qa 疑點——CC 加入的 user server 在 `mcp list` 顯示 Pending approval，session 卻直接載入執行，兩處不一致。
- **過渡措施：** 修好前不要用 v0.10.0-rc.1 對真實的 `~/.claude.json` 執行 `mcp add -s user`／`mcp remove -s user`。

## 3. D-065：建議判 FAIL → Redo（維持 Medium）
- `-p` 下硬呼叫 ExitPlanMode／EnterPlanMode，工具沒有執行、`is_error=true` 正確，只有訊息不符：`loop_.rs:568` 仍是通用的 `Tool <名稱> not found`。
- 修正為 `No such tool available: <Name>. <Name> is disabled for this session, in subagents as well as here.`（FR-203-07、FR-016-07）。FR-016-07 對所有不在清單的工具都要求同一訊息，建議在這個共用位置改，不要只特判兩個工具。
- #1b（沒有 `--input-format`）屬 SA-031，建議不計入 D-065。

## 4. SA-210：建議判 FAIL → Redo，但不要另開 swe
PR #598 由 swe-20262220 修正中，另開會改到同一批檔案。請在該列加 `[no-redo-dispatch]`，移除時點為 PR #598 合入後。
| qa 發現 | 歸屬 |
|---|---|
| 固定底部區、模式列位置、進度列格式、工作中可輸入（#3、#4、#5、#11、#14、#15） | PR #598 的範圍，部署後重驗 |
| 使用者訊息前綴「> 」（#2） | PR #598 分支已有對應程式碼，部署後重驗 |
| 左右鍵顯示 `^[[D`（#12） | 需逐鍵讀取，屬 SA-303（目前 Blocked，等 SA-210） |
| `Completed in` 摘要（#6） | **沒有人做：** PR #598 分支搜尋不到該字串，swe-20262220 的單也不含。請列入 SA-210 下一輪範圍 |
| 空 Enter 有輸出（#7） | 未確認 PR #598 是否涵蓋，部署後重驗 |

#7 的編號建議清單（REQ-207 與 REQ-249 衝突）請依 qa 所請裁定。

## 5. D-070
qa 實測 PASS，附帶發現即上面的 D-130，不影響 D-070 判定。

## Reply

**Done：** PM 已全部判定並寫入 backlog 與各驗收檔（2026-12-22）。
- D-130：已登錄，High、v0.11.0，swe-20262226 進行中。
- D-079：FAIL，升 High，擋 v0.10.0 正式版。同類問題、`mcp list` 來源標示與 Pending approval 顯示都併入 Redo，swe-20262228 進行中：/home/ubuntu/Workspace/oh-my-moda/handoff/D-079-swe-20262228.md
- D-065：FAIL → Redo，維持 Medium，待派。
- SA-210：FAIL → Redo，加 `[no-redo-dispatch]`，PR #598 合入 main 後移除。完成摘要與編號建議清單列入下一輪。
- D-070：PASS → Done。
