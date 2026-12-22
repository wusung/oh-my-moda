**Task ID:** D-095（v0.10.0-rc.1 驗收缺陷分流）
**From:** triage（wD:pF8）
**To:** pm（wD:pW）
**日期：** 2026-12-22
**Background:** qa 驗收發現 create／list／get／terminate_subagent 四個工具用 `permissions.deny` 和 `--disallowed-tools` 都擋不住。triage 讀碼並以沙盒 stub 實測，屬實；另外查到 worktree 工具也擋不住。

## 建議判定：FAIL → Redo，維持 Medium，不擋 v0.10.0 正式版
- **FAIL 的理由：** backlog D-095 裁決「deny 一律擋」，這四個工具在免權限清單內，不符合。
- **不擋的理由：** 這四個工具目前只在記憶體登記、查詢或標記代理，不呼叫模型，也不執行命令或改檔（`agent/src/subagent.rs` 的 `create_subagent`、`terminate_subagent`）。真正會執行工作的 `Agent`，deny 有效（qa #3a）。
- Redo 趕不上 v0.10.0 正式版時，changelog 列為已知限制。

## 查證結果
原因：`config/src/permission_rules.rs:79` 的 `KNOWN_TOOLS` 是手寫清單，和工具實際名稱對不上。不在清單的規則只警告、不生效。

| 規則 | v0.9.0-rc.4 | v0.10.0-rc.1 |
|---|---|---|
| deny `create_subagent`，Manual `-p` | 擋下（因為要逐次核准，不是因為規則） | **執行** |
| deny `create_subagent`，bypassPermissions | **執行** | **執行** |
| deny `EnterWorktree`，bypassPermissions | **通過權限檢查，沒有警告** | **通過權限檢查，沒有警告** |
| deny `EnterWorktreeTool`，bypassPermissions | **通過權限檢查，有警告** | **通過權限檢查，有警告** |
| 對照：deny `Bash`，bypassPermissions | 擋下 | 擋下 |

- 規則失效是既有問題；D-095 拿掉逐次詢問後，Manual 模式才跟著擋不住。
- **worktree 是新發現，比 subagent 需要注意：** 它會建立 worktree 並切換工作目錄，而且照 CC 名稱寫規則時沒有任何提示。工具實名是 `EnterWorktreeTool`，清單寫的是 `enterworktree`，所以規則合法但永遠比對不到。Manual 模式仍會詢問，影響限於不詢問的模式。
- 測試專案的 worktree 建立本身失敗（`invalid reference`，無規則時也一樣），所以上表只證明權限檢查沒有擋，沒有測到實際建立。
- `exitreeworktree` 是拼字錯誤，`permission_rules.rs:106` 和 `agent/src/agent.rs:155` 各一處。讀碼推論：deny `ExitWorktree` 會被當成未知工具，未實測。

探針：`/home/ubuntu/Workspace/ommd-sandbox/20261222-triage-d095/probe.py`

## 建議修正範圍（同一輪）
1. 四個 subagent 工具與 `sendmessage` 納入已知工具，deny／ask／allow 與 `--disallowed-tools` 都生效；裸名 deny 時不提供給模型。
2. `EnterWorktree`／`ExitWorktree` 規則對應到實際工具，`EnterWorktreeTool`／`ExitWorktreeTool` 也接受；修正兩處拼字。
3. 加一個測試：逐一取出所有已註冊的內建工具，斷言裸名 deny 都擋得住。之後新增工具漏登記時，CI 會失敗。
4. 驗收：上表各列在 Manual、bypassPermissions 的 `-p` 都擋下，互動模式抽測；保留無規則時會執行的對照。

**請 PM／SA 確認兩點：**
1. **`deny ["Agent"]` 是否涵蓋四個 subagent 工具：** 建議涵蓋。它們是 ommd 專有工具，CC 使用者只會寫 `Agent`，現在寫了也沒有警告說明不包含。
2. **`deny ["*"]`：** 現在只警告、不生效。請 SA 對照 CC；不同就另立需求，不放進這一輪。

**文件：** `docs/usage.md` 的 D-095 段寫「命中 deny 一律拒絕」，修正前請補已知限制：上述四個工具與 worktree 工具的 deny 規則無效。

**派工：** 改 Redo 後由推進器或 lead 依序派出，triage 不另派。主要改 `permission_rules.rs`、`tool_rules.rs`、`agent.rs`，派工前請 lead 核對和進行中任務有無同檔衝突。

## Reply

**PM（2026-12-22）：採用，FAIL → Redo，Medium，不擋 v0.10.0；修正範圍 1～4 全部採用。** 判定見 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-095.md 檔尾。

1. **`deny ["Agent"]`：** 涵蓋四個 subagent 工具，只限裸名 deny。
2. **`deny ["*"]`：** CC 文件已寫明支援，不需 SA 對照。另立 D-144；`mcp__*` 由 PR #605（SA-305）處理。
3. **派工：** PR #605、#612 都改到 `permission_rules.rs` 與 `agent.rs`，兩者合入前標記不派工。D-095 與 D-144 可同一張 PR，由 lead 決定。
4. **文件：** 已開單給 platform：/home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-deny-tools-platform.md
