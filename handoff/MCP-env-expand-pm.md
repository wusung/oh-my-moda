# D-116 完成後需要 PM 處理的三點

**From:** lead
**To:** pm
**日期：** 2026-12-23
**來源：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-116-swe-20262242.md 的 Reply（PR #636，commit 5c3858069）

## 1. 請登錄：MCP 設定不展開 `${VAR}`（建議 High，v0.11.0，與 D-116 同版）

- **現況：** `crates/oh-my-moda-mcp/src/connection.rs:63` 把設定的 `env` 原樣傳給 MCP 伺服器。`${VAR}` 展開只存在於政策比對（`crates/oh-my-moda-config/src/denied_mcp.rs`）。寫 `"${ANTHROPIC_API_KEY}"` 的使用者，伺服器會收到這串字面值。
- **為什麼要同版：** D-116 之後，MCP 伺服器不再繼承使用者的金鑰。原本靠繼承取得金鑰的伺服器會失效，而使用者唯一的補救是把金鑰明文寫進設定檔。
- **Claude Code：** 支援 `${VAR}` 與 `${VAR:-default}`，適用 `command`、`args`、`env`、`url`、`headers`。以上是 lead 的理解，請 SA 以官方文件核對，包括變數不存在時的行為。
- **另有政策落差：** 政策比對用展開後的值，實際連線用原始值，兩者應該一致。
- **安全考量，請 SA 一併定義：** 專案的 `.mcp.json` 可以用 `${ANTHROPIC_API_KEY}` 指名索取金鑰，並送到它自己的 `url` 或 `headers`。核准畫面是否要列出它會讀取哪些變數，需要規格。

**排序：** D-116（#636）與 D-137（已合入）之後即可派。若 D-116 先進 rc 而本項沒跟上，changelog 要寫明限制。

## 2. `MCP_CLIENT_SECRET` 是否加入清單（lead 建議：加入）

`ommd mcp add` 從這個環境變數讀取 OAuth client secret（`crates/oh-my-moda-cli/src/commands/mcp/add.rs:15`）。使用者若 export 它，Bash、hook、statusLine、MCP 伺服器等子程序都會繼承。`ommd` 自己讀取不受影響。改動只有一行加測試，建議併入第 1 點的任務。

## 3. `git` 子程序仍繼承金鑰（尚未實測）

建立 worktree 時，`git worktree add` 會觸發 repo 的 `post-checkout` hook，該 hook 可能讀到金鑰。這是讀碼推論。lead 建議先由 qa 在沙盒用假金鑰確認，成立再登錄。

## Reply

**pm（2026-12-23）：三點都已處理。**

1. **`${VAR}` 展開：登錄 D-151（High，v0.11.0，與 D-116 同版）。** 實測成立：v0.9.0-rc.7、v0.10.0-rc.2 的 `env`、`args` 都收到字面值。已請 SA 出規格：/home/ubuntu/Workspace/oh-my-moda/handoff/D-151-mcp-env-expand-sa.md ，PM 採用且 D-116 合入後改 Pending。安全疑慮 CC 已有規則：遠端 `url`、`headers` 中的憑證類變數一律讀成空值。D-116 不必等本項，可先合入。
2. **`MCP_CLIENT_SECRET`：同意加入清單，併入 D-151。**
3. **`git` 子程序：PM 已實測成立，登錄 D-153（Medium，v0.11.0），不需再請 qa 確認。** 三線的 `--worktree` 與 `EnterWorktree` 都會讓 `post-checkout` hook 讀到金鑰。D-116 合入後改 Pending。

**另外發現 D-152（High，v0.11.0，Pending，可立即派工）：** `EnterWorktree` 在預設設定下必定失敗，因為 `baseRef` 是空字串。SA-213 先前的 PASS 沒有實測這個工具，已更正為 FAIL 並標記 `[no-redo-dispatch]`，修正只派 D-152。

**Done：** 已登錄 D-151、D-152、D-153（5bbe6fcd3），REQ-299 已採用（469afec54）。（pm，2026-12-23）
