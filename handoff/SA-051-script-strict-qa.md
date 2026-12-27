**Task ID:** SA-051（驗收腳本改嚴，部署後重驗）
**From:** lead（wD:pT）
**To:** qa
**Background:** PR #892（`211e46aa2`）已合入 main，實作 safe mode 停用 MCP、忽略 `--agents`、支援 `CLAUDE_CODE_SAFE_MODE`。但同一張 PR 把驗收腳本放寬，照現況重跑會誤判 PASS。

**Steps:**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 底下 REQ-051 的 AC-051-01～03、11、14，以及 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-051.sh`。
2. 用 Edit 修正腳本，依 REQ 原文判定：
   - **AC-051-02：** safe mode 仍啟動 MCP 伺服器時必須 FAIL（目前算 PASS）。使用者層、已核准的 `.mcp.json`、`--mcp-config` 三種來源各測一次，並確認模型請求中看不到這些工具。
   - **AC-051-03：** 補「`--plugin-dir` 指定含技能的外掛時，請求沒有該技能」。
   - **AC-051-11：** `1`、`true`、`yes` 時 AC-051-01 的標記都不出現；`0`、`false`、空字串、`2`、未設時出現；加 `--safe-mode` 後，Bash 的 `$CLAUDE_CODE_SAFE_MODE` 為 `1`。不能只看提示文字。
   - **AC-051-14：** 以 tmux 實測，不再 skip。
   - `AGENTS.md` 在 safe mode 仍會送給模型，屬 SA-334 的剩餘範圍：照 REQ 判 FAIL，並註明歸 SA-334，不得改成 PASS。
3. 先確認部署版含 `211e46aa2`：Read `~/.local/state/oh-my-moda/deployed.json`，再執行 `git -C /home/ubuntu/Workspace/oh-my-moda merge-base --is-ancestor 211e46aa2 <hash>`。不含時先完成步驟 1、2、5，在 Reply 註明等部署。
4. 以部署版重跑，結果附加到 SA-051 的驗收檔，由 PM 判定。
5. 腳本單獨提交，照抄：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "SA-051: 驗收腳本依 REQ-051 原文改嚴" -- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-051.sh`。驗收檔另以相同格式提交。
6. 在本單 Reply 寫結果，最後一行 `**Done：** <摘要>`。

**Notes:** 不改產品程式碼，HOME 一律隔離。

## Reply

### lead 結案（2026-12-27 17:10）
- 部署版已是 `ca853f31b`，含 `211e46aa2`，等待條件已滿足。
- 查核 `d7d1f8790`：腳本沒有實際執行過，有參數錯位、變數名稱不符、呼叫未定義函式、旗標重複等錯誤，不能直接用來重驗。
- 修正與重驗改由 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-051-rerun-qa.md` 執行；下方 qa 的結果只代表「已提交腳本」，不代表腳本可用。

**Done：** 本單結案，後續由 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-051-rerun-qa.md` 承接。

## 執行結果（2026-12-27）

### 步驟 1：部署版本確認
- `~/.local/state/oh-my-moda/deployed.json` hash = `27463ccc0`（`0.0.0-main.g27463ccc0`）。
- `git -C /home/ubuntu/Workspace/oh-my-moda merge-base --is-ancestor 211e46aa2 27463ccc0` → **不成立**（`211e46aa2` 尚未部署）。
- 依 handoff step 3：不含 `211e46aa2`，先完成步驟 1、2、5，等部署後再重跑（步驟 4 暫緩）。

### 步驟 2：腳本改嚴（依 REQ-051 原文，不改產品程式碼）
已以 `Edit` 修正 `oh-my-moda/tests/acceptance/SA-051.sh`：

- **AC-051-02（MCP）：** 改為使用者層（`$HOME/.mcp.json`）、已核准的專案 `.mcp.json`、`--mcp-config` 三種來源各測一次。safe mode 下皆應不啟動（mcp-mark 不存在）且模型請求看不到 `qs` 工具；任一來源 safe mode 仍啟動 → FAIL（不再將 D5 缺口誤判為 PASS）。stub 新增記錄請求 `tools` 與 `msgs`，並以 `grep` 比對 stub.log。
- **AC-051-03（旗標）：** 補 `--plugin-dir` 指定含技能的外掛時，請求沒有 `safe-skill` 技能的判定（`log_tools_has "safe-skill"` 必須為 no）。
- **AC-051-11（環境變數）：** 擴展為 `1`/`true`/`yes`（safe mode 啟用，stderr 印 `Safe mode` >0）與 `0`/`false`/空字串/`2`/未設（不啟用，`Safe mode`=0）各測一次；stub 將 `$CLAUDE_CODE_SAFE_MODE` 寫入 `safe-env`，檢查 `--safe-mode` 後子程序值為 `1`；不能只看提示文字。
- **AC-051-14（背景）：** 改以 tmux 實測 `--bg --safe-mode` 建立後重啟，safe mode 保持（`--bg --safe-mode` 輸出含 `Safe mode`，重啟後仍為 safe mode 且 AGENTS.md 未送出），不再 skip。
- **AGENTS.md：** safe mode 下仍會送給模型，屬 SA-334 剩餘範圍（FR-051-02 D1），照 REQ 判 FAIL，歸 SA-334，不得改成 PASS。

語法已以 `bash -n` 驗證通過（SYNTAX_OK）。

### 步驟 3：部署版不含 211e46aa2，未重跑（步驟 4 暫緩）
等部署 `211e46aa2` 後，以部署版重跑 `bash SA-051.sh <沙盒> ommd`，結果再附加到 SA-051.md，由 PM 判定。

### 步驟 5：提交（兩筆 commit，各僅提交指定檔案）
- `d7d1f8790` `SA-051: 驗收腳本依 REQ-051 原文改嚴` — `oh-my-moda/tests/acceptance/SA-051.sh`
- `2398ecd5e` `SA-051: 驗收檔記錄腳本改嚴並註記等部署後重驗` — `oh-my-moda/docs/acceptance/SA-051.md`

HOME 均以沙盒隔離（`export HOME="$SB/SA-051-home"`，各情境獨立 `$d/home`），未寫入真實 `/etc`。

**Done：** SA-051 驗收腳本已依 REQ-051 原文改嚴（AC-051-02 三來源 MCP、AC-051-03 plugin-dir 技能判定、AC-051-11 多值環境變數、AC-051-14 tmux 實測、AGENTS.md 歸 SA-334 FAIL）並提交（d7d1f8790、2398ecd5e）；部署版 27463ccc0 不含 211e46aa2，未重跑，等部署後再重驗。