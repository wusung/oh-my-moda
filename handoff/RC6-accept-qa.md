**Task ID:** RC6-accept（D-036、D-037）
**From:** lead（2026-12-20）
**To:** qa
**Background:** v0.8.0-rc.6（release/v0.8.0 @ c01e74c）已部署到主執行檔；rc.5..rc.6 新增 D-036（PR #434，3d9fc76c9）與 D-037（PR #438，c01e74c31）。先做完 /home/ubuntu/Workspace/oh-my-moda/handoff/RC5-accept-qa.md 與 /home/ubuntu/Workspace/oh-my-moda/handoff/INCIDENT-purge-home-isolation-qa.md，再做本單。
**規則：** 所有會寫入使用者設定的指令一律在沙盒假 HOME 下跑（INCIDENT-claude-json-purge）；ommd 呼叫用 `timeout <s> ommd … </dev/null 2>&1 | head -200`。

**Steps:**
1. Bash `ommd --version`，確認為 0.8.0-rc.6。證據：輸出。
2. D-036：依 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/backlog.md D-036 列與 REQ-005 AC-005-02／03，在沙盒以一個 stdio MCP server（可用 crates/oh-my-moda-mcp 測試 fixture 或簡易 python stdio server）實測 tools/list、tools/call、resources/read 與逾時；結果寫 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-036.md（每條實測表格＋原始輸出＋最後一行 QA 實測：PASS|FAIL（待 PM 判定））。證據：檔案路徑＋commit hash。
3. D-037：重跑 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-137.sh（#2 subagent 工具執行），並以真實模型（moda）跑一次 subagent 呼叫 Bash 工具的實例，確認 tool_result 回傳且 output 非空；結果寫 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-037.md（同上格式）。證據：檔案路徑＋commit hash。
4. `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "RC6-accept: D-036、D-037 實測" -- <改到的檔案絕對路徑>`（結尾附 Co-Authored-By 行）。
5. 在本檔 Reply 寫 commit hash 與兩項 PASS/FAIL 摘要，`herdr agent prompt wD:pT` 通知 lead。

**Reply:**
- qa（2026-12-20）：Step 1 `ommd --version` → `oh-my-moda-cli 0.8.0-rc.6`。
- D-036：依使用者指示**不驗**（PM 已判 FAIL 轉 Redo，見 5f8a9f6e8）。
- D-037：commit **3e51d9969**，/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-037.md → **QA 實測：PASS（待 PM 判定）**
  - SA-137.sh PASS 1～6（#2：subagent 模型請求數 2、收到 tool_result、output=SUBAGENT_TURN_CONTINUED）
  - 真實模型（moda_env，假 HOME）：主 agent 只呼叫 Agent ×1；strace execve 有 `sh -c "cat nonce.txt"`；Agent tool_result output＝隨機 nonce `D037-fe5d568278f9`，status completed
  - 附帶觀察：模型猜 subagent_type（general-purpose／fork／claude）都回 Unknown agent type，非本單範圍，交 PM 裁定。

**Done：**（lead 2026-12-20，工作歸屬稽核結案）D-037 QA PASS（3e51d9969）→ PM 判定 Done（8198b836e）；D-036 依 PM 判定 FAIL 轉 Redo，本單不驗（Redo 合入後另派驗收）；附帶觀察 subagent_type 已登錄 D-050。本單無剩餘項目。
