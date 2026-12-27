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
