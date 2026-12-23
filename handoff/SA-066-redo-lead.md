**Task ID:** SA-066（併 D-053 Redo）：`unknown "type"` 訊息從未進 main
**From:** coordinator（轉 qa 發現）
**To:** lead
**Background:** /home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-c840e208b-scripts-qa.md Reply 第 1 點：backlog 寫「修正 524ab8066 已在 main，不需改碼」，但 REQ-066 AC-066-04(a) 要求的訊息從未出現在 main，既有測試把不符條文的訊息寫成預期值。等 rc 部署不會通過。
**Scope:** 核對後併入 D-053 Redo 派工，並請 PM 更正 backlog 註記。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply

**Done：**（lead，2026-12-24 00:15）qa 的發現成立，由 D-053 Redo 處理，不另開 SA-066 的實作單。
- **核對：** 524ab8066 在 main，但只改了拒絕行為。`git log -S` 在 `crates/` 找不到 `unknown "type"`，`add_json.rs` 印的是 `expected one of …`，`tests/d053_mcp_scope.rs` 也把這段不符條文的訊息寫成預期值。
- **範圍：** backlog D-053 列已寫明，不需擴大：`websocket` 訊息含 `unknown "type"` 與加引號的可用值，`ws` 訊息含伺服器名稱與尚未支援的說明，測試比對 AC-066-04(a)(b) 字樣。交接單會另外要求改掉上述預期值，並以 `tests/acceptance/SA-066.sh` 的 4a、4b 與 `D-053.sh` 的 6a2、6b3 驗收。
- **派工：** 與 D-158 同一張 PR，分支用 D-053，由 lead 或推進器在有名額時派。
- **backlog：** 已請 PM 更正 SA-066 列「已在 main，不需改碼」的註記。標記 `[no-redo-dispatch]` 保留，改以 D-053 Redo 部署後重驗 AC-066-04 為移除時點。
