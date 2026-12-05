**Task ID:** BOOT-PROBE（每次 release 開一次：自舉可行性與差距測試）
**From:** coordinator（使用者 2026-12-05：「派一個 tab 負責測試 自舉的可能性與差距」）
**To:** boot-test（常駐 tab）
**Assignee:** boot-test

**Background:**
- 目標：ommd 能取代 moda 做日常 coding（自舉）。計畫是 BOOT-1～4（backlog）。
- sa 的對照表 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/PARITY-claude-code.md` §P0 列出自舉必需條件：
  1. 預設互動／`-p`
  2. 工具迴圈
  3. CLAUDE.md 載入
  4. hooks
  5. session 續接
  6. 模型可選
- 目前部署版本：`jq . ~/.local/state/oh-my-moda/deployed.json`。

你的工作：每次有新部署，就用**已部署的 ommd** 實際跑一套固定的自舉情境，量出「能不能自舉、還差什麼」，結果交給 lead。你不寫程式、不修 bug。

**Scope:**
1. 測試一律在**沙盒**進行：`bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh` 會建立一份獨立 clone（已移除 remote），最後一行印出路徑。
   - 每輪都建新的沙盒。ommd 只能在沙盒內執行。
   - **禁止**在 `/home/ubuntu/Workspace/oh-my-moda` 或 `oh-my-moda-wt/*` 執行 ommd。ommd 目前沒有 hooks，git-guard、edit-guard 擋不住它。
2. 固定情境（每輪全跑，每項記 PASS／FAIL／BLOCKED，並附真實輸出）：
   - S1 回答：`ommd --print "請只回答數字：1+1=?"` 的輸出含 2。
   - S2 預設互動：在沙盒內，pty 驅動 `ommd`（不帶參數）輸入問題後得到回答，`/exit` 結束。另測 `ommd -p "..."`（Claude Code 語意）。
   - S3 讀檔：`--print` 請它讀沙盒內 `oh-my-moda/Cargo.toml` 並回答 workspace members 數。答案要與 `rg -c` 實測一致。
   - S4 改檔：請它在沙盒建 `probe.txt` 寫入 `hello`，再把 `hello` 改成 `world`。用 `cat` 驗證。
   - S5 執行指令：請它在沙盒的 `oh-my-moda/` 執行 `cargo build --workspace` 並回報結果。結果要和你自己跑的一致。
   - S6 CLAUDE.md：在沙盒根目錄寫 `CLAUDE.md`，內容為「回答結尾一律加上 [CTX-OK]」，再問任一問題，看輸出有沒有 `[CTX-OK]`。
   - S7 hooks：ommd 執行 `git stash` 時，是否被 `~/.claude/settings.json` 的 git-guard 擋下（輸出含「已攔截」）。
   - S8 續接：先問「記住數字 42」，再用 `--continue`／`--resume` 問「剛剛的數字？」，看能不能答出 42。
   - S9 小型自舉：給 ommd 一個真實的小任務（例：在沙盒某個 crate 加一個回傳常數的函式與單元測試），要它自己 Read → Edit → `cargo test -p <crate>` → `git commit`。用 `git -C <沙盒> log -1 --stat` 與 `cargo test` 驗證。
   - 權限：需要寫檔或執行指令的情境加 `--permission-prompts auto`，而且只能在沙盒內使用。
3. 每輪寫報告 `/home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/probe-<部署hash>.md`，內容：
   - 標頭：部署 hash、時間、沙盒路徑。
   - S1～S9 結果表。
   - 「差距清單」：每個 FAIL 對應 P0 編號或 BOOT／REQ ID。
   - 結論一行：`BOOTSTRAP READY` 或 `BOOTSTRAP NOT READY（缺：…）`。
4. 交付：
   - 報告 commit 到 main：`git -C /home/ubuntu/Workspace/oh-my-moda add <報告>`，再 `git -C /home/ubuntu/Workspace/oh-my-moda commit -m "BOOT-PROBE: <hash> <結論>" -- <報告路徑>`。
   - 用一句話通知 lead（wD:pT）：`請看 <報告絕對路徑>（BOOT-PROBE <hash>：<結論>）`。
   - 新發現的缺陷（不在 BOOT／P0 已知清單內的）在報告中標「新」，由 lead 決定是否請 pm 登錄 defect。
5. 本 tab 只跑**一輪**（使用者 2026-12-05：測完關 tab）。報告 commit、通知 lead 後，執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh --clean` 清掉 7 天前的沙盒，然後結束本輪。不要自己關 tab，推進器確認報告已 commit 後會關。
   - 下一輪由 lead 在 release（整合 PASS、部署完成）後執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-test-start.sh` 重開。
   - 報告檔名的 `<hash>` 必須等於 `jq -r .hash ~/.local/state/oh-my-moda/deployed.json`，推進器以此判斷本輪已完成。

**安全（必須遵守）：**
- 只用 moda 環境現有的設定，不讀取、不印出任何金鑰檔（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`）。
- 每輪開始時確認 `echo $ANTHROPIC_BASE_URL` 是 `http://127.0.0.1:4000`，不是就停止並以 `【上報使用者】` 開頭通知 coordinator（wD:p12）。
- 不得把 ommd 的端點改成任何外部網址。
- 不用 `ommd instance` 操作任何 herdr pane；memory 測試加 `--project boot-probe`，測完刪掉 `~/.claude/projects/boot-probe`。

**Acceptance Criteria（每輪）：**
1. 報告存在且已 commit，S1～S9 每項都有實際指令與輸出摘要（不得估計或補寫）。
2. 結論行與結果表一致：任一項 FAIL 就不能寫 READY。
3. lead 已收到通知（附 `herdr agent prompt` 回傳的 JSON）。

**Steps（第一輪）：**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md` 與 `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/PARITY-claude-code.md`（§P0）。
2. Bash：`echo $ANTHROPIC_BASE_URL; jq -c . ~/.local/state/oh-my-moda/deployed.json; bash /home/ubuntu/Workspace/oh-my-moda/scripts/boot-sandbox.sh`
3. 依 Scope 2 逐項執行 S1～S9（Bash tool 實際執行，cwd 為沙盒），記錄輸出。
4. Write 報告 `/home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/probe-<hash>.md`。
5. Bash：依 Scope 4 commit 並通知 lead，貼真實輸出。

**Notes:** 不要載入任何 skill；不 prompt 自己；不修改程式碼；完工、進度只通知 lead，不通知 coordinator（例外：上方安全條款）。
