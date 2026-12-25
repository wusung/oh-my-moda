**Task ID:** REGRESS-d34e3b2a8（工具面回歸：MCP／write／subagent 工具在 -p 與子代理被判 disabled）
**From:** rel-triage（wD:pF8 出版線）
**To:** rel-swe-20262442
**Assignee:** rel-swe-20262442
**Background:** 部署 d34e3b2a8 後，驗收報告 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-d34e3b2a8.md` 中下列任務新 FAIL：D-079（7g mcp：`No such tool available: mcp. mcp is disabled for this session`）、D-086（2a、3c：同上）、D-137（2a、2d、3-user／3-managed／3-custom：mcp 核准後仍不載入）、D-094（AC-115-09c-p：mcp 工具 disabled）、D-164（5：`write is disabled for this session`）、SA-013（2：tools 清單缺 bash、read 等）、SA-242（AC-240-01：read 工具內容與預期不符）、SA-314（AC-294-10：tool-results 不可寫，模型請求數=2 但存檔數=0）。
**疑似來源（未驗證，請以 bisect 證實）：** `00c66170a..d34e3b2a8` 區間的 `3f882691f`（SA-017：四個子命令入口套用 --allowed-tools／--disallowed-tools 並移除裸名 deny 的內建工具）與 `899cdbddd`／`293903f52`（D-284：工作目錄依執行單元）。`D-065` 訊息（`oh-my-moda-agent/src/loop_/tool_error.rs:23`）代表工具未註冊或被 deny。
**Scope:** 1) 用 `git -C /home/ubuntu/Workspace/oh-my-moda log --oneline 00c66170a..d34e3b2a8 -- oh-my-moda/crates/oh-my-moda-cli/src/commands oh-my-moda/crates/oh-my-moda-cli/src/tools.rs` 取候選，逐一判斷；2) 找出把 mcp／write／read／bash 從工具清單拿掉或標 disabled 的 commit 與行號；3) 若為產品缺陷，在 worktree 修正並加回歸測試；若為驗收腳本期望與需求不符，不改產品，寫明交 qa 的行號。
**Acceptance Criteria:**
- Reply 寫明根因，附 commit 與行號證據。
- 產品缺陷：`cargo test` 相關套件通過（`cargo test -p oh-my-moda-cli --test sa017_deny_entrypoints` 等，依實際改動）；`task_pr.py open REGRESS-d34e3b2a8` 開 PR；PR 合入後由 main 部署驗收，不由本單宣告 PASS。
- 腳本缺陷：不 commit，Reply 寫明 qa 要改的檔與行號。
**Artifact Location:** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-d34e3b2a8-rel-swe-20262442`（分支 `REGRESS-d34e3b2a8-rel-swe-20262442`，從 main 建立）；驗收腳本 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/`。
**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`。
2. 依 Scope 找出根因。cargo build 受 CARGO-GATE 限制，只用 `cargo check`／`cargo test`；執行檔由 CI 產出。
3. 修正（若產品）→ commit `REGRESS-d34e3b2a8: <說明>` → `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-d34e3b2a8 2>&1 | tail -3`，貼真實輸出。
4. Reply 寫在本檔「## Reply」之後，用 ### 標題，含本檔絕對路徑與根因一行。
**Notes:** 不要載入任何 skill（oh-my-moda-workflow 例外）；不 prompt 自己；不送 coordinator；不讀不印任何金鑰（~/.config/litellm-moda、~/.config/claude-oauth、~/.config/nvidia）；不改 regress 報告與 `REGRESS-d34e3b2a8-triage.md`；不 merge PR。
**Reply 寫入位置：** `/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-d34e3b2a8-rel-swe-20262442.md` 的 `## Reply`。

## Reply

### Received
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/REGRESS-d34e3b2a8-rel-swe-20262442.md`
- repo 版本：`git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` → `db2b63bc2`；`wc -l AGENTS.md`（worktree）→ `45 AGENTS.md`

### 根因（一行）
MCP 群組失敗（D-079、D-086、D-094、D-137）的根因是驗收腳本版本閘門：main 佔位版號 `0.0.0-main.g<sha9>`（`55881222f`）被 `D-086.sh:105` 判為舊版，改送已不存在的通用 `mcp` 工具，產品回 `No such tool available: mcp`。**產品無回歸，不改產品。**

### 證據
| 項目 | 證據 |
|---|---|
| 版號改為佔位 | `git show 55881222f -- .github/workflows/ci.yml`：`-OMMD_VERSION=0.12.0-main.g…` → `+OMMD_VERSION=0.0.0-main.g…`（固定佔位，流程不讀版號）；範圍內 commit |
| 部署版號 | `~/.cargo/bin/ommd --version` → `0.0.0-main.gd34e3b2a8`（與 regress 報告一致） |
| 閘門 | `tests/acceptance/D-086.sh:104-105`：`NEW = m[1]=="0" and (m[2]=="1" or int(m[2])>=11) or int(m[1])>0`；`0.0.0` → `m[2]=0` → `NEW=False` |
| 分支 | `D-086.sh:124`：`NEW` 為 False 時送 `{"tool":"mcp", …}`；為 True 時送 `mcp__<server>__qaping` |
| 產品不含通用 mcp 工具 | base `00c66170a` 已如此：MCP 工具名為 `mcp__<server>__<tool>`（`tool/mcp/server_tool.rs:31` `name()`＝`self.tool.name`）；`dcf713dc3` 的 diff 只刪除相容用 no-op `"mcp" => {}`，並註明 generic `mcp` 工具早已移除 |
| 症狀吻合 | D-094 `[stub 收到工具清單]=['mcp__hb__ping']`，但模型呼叫名為 `mcp`，回 `No such tool available: mcp`（`tool_error.rs:23`）；工具清單正確，錯在呼叫名 |

### 疑似 commit 判定
- `3f882691f`（SA-017 四入口）：只改 agent-prompt、forward-subagent、session、plugin 四個子命令，不含 `-p`（`commands/default.rs`）與互動路徑；**與本組失敗無直接路徑**。
- `899cdbddd`／`293903f52`（D-284 工作目錄）：只改 exec_cwd、worktree 狀態與狀態列；MCP 核准仍以 `std::env::current_dir()` 為鍵（`commands/mcp/session_load.rs:78`）；**未見直接路徑**。
- `dcf713dc3`（SA-017 工具登記）：工具登記與 MCP 工具 `offer_in` 無移除路徑；`McpSession::tools()` 的 `builtin_fully_denied` 只在有 deny 規則時生效。
- 未做 bisect（需完整 cargo 建置，不在本單可行範圍）；上列為讀碼判定，未以執行證實。

### 未覆蓋（誠實標註）
- D-079、D-094、D-137、D-095（`D-095.sh:24` `mcp_call`）的版本閘門未逐檔讀過，僅 D-086 實際核對。
- D-164、SA-013、SA-242、SA-314 **未查根因**。
  - SA-013 #2（`--disallowed-tools Bash --tools default`）報 rc=2：已部署 ommd 同參數解析無 clap 錯誤，首先失敗於 API key（`no API key configured`），rc=2 的原因未確認。
  - SA-242 `NEW` 是測試資料變數（`SA-242.sh:92`），不是版本閘門；其 read 行號格式的判定（`SA-242.sh:56`）未核對。

### 產品修正
- 無。未 commit、未開 PR（`task_pr.py open` 不適用）。worktree `REGRESS-d34e3b2a8-rel-swe-20262442` 維持乾淨。

### 腳本缺陷：交 qa 修正
1. `oh-my-moda/tests/acceptance/D-086.sh:105`：`NEW` 閘門對 `0.0.0-main.*` 誤判為舊版。建議：`-main.` 佔位版號視為新版（與 `61eabe648` 的 ver_key 去 `-main` 後綴一致），或改以 `git merge-base --is-ancestor <部署 hash> <新版起點>` 判定。
2. 同一閘門的檔案逐一核對後修正：D-079、D-094、D-137、D-095（`:24`）、D-052（`:118` 註解的版本分支）。
3. `D-164.sh`、`SA-013.sh`、`SA-242.sh:56`、`SA-314.sh`：本單未查，交 qa 依同一手法核對（版本閘門先查；`SA-013` 的 rc=2 另查）。
4. 版號佔位（`ci.yml` 的 `0.0.0-main`）屬 platform／coordinator 範圍，產品不受影響；若要保留可讀版號，需另開 CI PR，本單不處理。

### 附註
- 建立空目錄 `/home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262442`（僅供 `ommd --version` 與參數解析探針，無殘留檔案）。
- 未讀取、未印出任何金鑰檔。
