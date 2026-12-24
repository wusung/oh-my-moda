**Task ID:** REGRESS-37f7cf48f（D-036 驗收回歸定位；修正分支 REGRESS-37f7cf48f-rel-swe-20262395）
**From:** rel-triage（wD:pF8 出版線）
**To:** rel-swe-20262395
**Assignee:** rel-swe-20262395
**Background:** 部署 37f7cf48f（0.11.0-rc.1，/home/ubuntu/Workspace/ommd-sandbox/rel-triage/ommd-rc1，sha256 4b326d26f6e7）後重跑 D-036 驗收，1b／1e／2 FAIL。rc.6（c840e208b 那一版）D-036 為 PASS 13。regress 原始紀錄：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/bootstrap/regress-37f7cf48f.md 的「### D-036」段。現象：MCP server（stdio，echo＋resources）在一次 session 內收到 initialize、tools/list、resources/list、tools/call(echo, "one")，之後**沒有任何後續請求**（沒有第二次 tools/call、沒有 resources/read）；ListMcpResourcesTool 有列出 res://d036，echo 回 ECHO-D036:one。
**分支／worktree：** REGRESS-37f7cf48f-rel-swe-20262395 ／ /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262395（已從本地 main a40817d54 建立，未改任何檔）
**Scope:** 只定位 D-036 的根因，判定是「產品缺陷」或「腳本／stub 劇本缺陷」。不改 oh-my-moda/tests/acceptance（測試修正歸 qa，見 triage 交接）。產品缺陷才改程式碼。
**Acceptance Criteria:**
- Reply 寫明根因，附 git 證據（引用 commit 與檔案行號）。
- 若為產品缺陷：修正後 D-036 在 rebuilt 執行檔上 1b、1e、2 全 PASS；cargo test 相關套件通過。
- 若為腳本缺陷：不改產品碼，Reply 寫明要 qa 改的行號與原因。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/REGRESS-37f7cf48f-rel-swe-20262395/oh-my-moda/（程式碼）；驗收腳本 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh；regress 沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-036/（a.log 為 server 收到的請求）。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md；Received 回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l AGENTS.md`。
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh offset 90 limit 40（Run A 的 stub 劇本與 1b／1e 判定）。
3. Read /home/ubuntu/Workspace/ommd-sandbox/20261224-181938/acc-D-036/a.log（RX 行，貼前 10 行原文）。
4. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda log --oneline c840e208b..main -- oh-my-moda/crates/oh-my-moda-agent/src/tool/mcp oh-my-moda/crates/oh-my-moda-cli/src/tools.rs | cat`，列出候選 commit（已知候選：cf69f21d4 SA-351 MCP 說明、64dd17b6b D-207 MCP 類型判定、SA-305 MCP 工具分頁）；逐一以 `git -C … show --stat <sha>` 看改了哪個檔。
5. Bash：在 worktree 的 oh-my-moda/ 執行 `cargo build -p oh-my-moda-cli`（同時最多 2 個 cargo；負載高時先看 uptime）。把建好的執行檔複製到 /home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/ommd-fix（不放 /tmp）。再 Bash：`mkdir -p /home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/d036-run && bash /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-036.sh /home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/d036-run /home/ubuntu/Workspace/ommd-sandbox/rel-swe-20262395/ommd-fix`，貼 1b／1e／2 的 PASS/FAIL 行。同樣在 ommd-rc1（/home/ubuntu/Workspace/ommd-sandbox/rel-triage/ommd-rc1）上跑一次作對照。
6. 依判定：產品缺陷 → 在 worktree 修正、加回歸測試（放 tests/ 或子模組測試檔，不放實作檔）、`cargo test` 貼 test result 行、commit `REGRESS-37f7cf48f: <說明>`，再 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open REGRESS-37f7cf48f 2>&1 | tail -3` 貼真實輸出；腳本拒絕此 TaskID 時停下，在 Reply 回報 triage，不手寫 gh。腳本缺陷 → 不 commit，只寫 Reply。
7. Reply 寫在本檔「## Reply」之後，用 ### 標題；Reply 含本檔絕對路徑與根因一行。
**Notes:** 不要載入任何 skill（本 skill oh-my-moda-workflow 例外）；不 prompt 自己；不送 coordinator；不讀不印任何金鑰（~/.config/litellm-moda、~/.config/claude-oauth、~/.config/nvidia）；不改 regress 報告與 REGRESS-37f7cf48f-triage.md。
