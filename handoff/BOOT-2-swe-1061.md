**Task ID:** BOOT-2
**From:** Lead（wD:pT）
**To:** swe-1061
**Assignee:** swe-1061

**Background:**
使用者 2026-12-05 原話：「調整開發順序。讓 ommd 先可以回答問題到自舉」。BOOT-1（回答模型迴路）已驗收 PASS（8118f43）並部署。目前 ommd CLI 無路徑觸發 `Agent::run`（D-002 遺留），模型無法呼叫任何工具。本單補上工具迴圈，是 BOOT-3（hooks）之前的前置。backlog BOOT-2 列；BOOT-pm.md。

**Scope:**
1. CLI 兩條路徑接線至 agent 工具迴圈：`ommd --print "<prompt>"`（無互動）與互動模式。模型可呼叫 **Read、Edit、Write、Bash** 四個工具；工具結果（含錯誤）作為 tool result 回饋模型；多輪，直至模型不再呼叫工具並產出最終回答。
2. Edit 工具 `old_string` 找不到（或不唯一）→ 錯誤訊息回饋給模型，迴圈繼續；不得 panic、不得靜默成功。
3. 最終回答印到 stdout；端點不可達等錯誤沿用 BOOT-1 行為（明確錯誤訊息、exit code 非 0、不 panic）。
4. 參考既有實作：`crates/oh-my-moda-agent/src/tool/`（Tool trait、`FsTool`、`BashTool`）、`crates/oh-my-moda-agent` 的 `Agent::run`；CLI 側 `crates/oh-my-moda-cli/src/main.rs`。先 `rg "Agent::run" crates/` 找現有接線點與缺口。
5. **不做**：BOOT-3（PreToolUse/Stop hooks、git-guard 等對接）；stream-json／`--output-format`；BOOT-1b／`--model` 行為變更；SA-125 之外的 `/permissions` 行為；不動 develop 以外分支。
6. 測試一律用假端點（mock server，見 `tests/common/mod.rs` 的 `with_mock_env` 模式）與暫存目錄；**禁止**對 `http://127.0.0.1:4000` 或任何真實端點發請求；不得讀取 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`；不得讀寫真實 `~/.claude/settings.json`（測試用暫存 HOME/settings）。

**Acceptance Criteria:**（PM 於部署後以已部署執行檔實測；你這邊以假端點＋暫存檔驗證邏輯與錯誤路徑）
1. `ommd --print "讀 <暫存檔絕對路徑> 並把 foo 改成 bar"` 執行後，該暫存檔內容確為 foo→bar（PM 驗收；你以 mock 模型回放 tool_use 序列作為整合測試）。
2. `ommd --print "執行 echo ok 並回報結果"`：輸出含 `ok`（同上）。
3. 對模型回傳的 `old_string` 不存在：工具回傳錯誤給模型，模型可據此再試或如實回報；無 panic、無靜默成功。（單元／整合測試斷言 tool_result 含錯誤訊息且迴圈續行）
4. 多輪迴路：mock 模型連續發出 ≥2 次 tool_use 後才給最終回答，ommd 正常結束並印出最終回答。
5. `cargo test --workspace` 全綠、`cargo build --workspace` 通過（貼真實輸出）；測試零真實網路、零金鑰（commit 前 `rg -i 'master_key|ANTHROPIC_API_KEY' --no-heading` 自查並在報告註記結果）。
6. 交付 `docs/test-reports/BOOT-2.md`、`docs/qa/BOOT-2.md`（真實輸出；互動路徑可用 pty 實測）。

**Steps**
1. Read `/home/ubuntu/Workspace/oh-my-moda/AGENTS.md`（回覆附 `git -C /home/ubuntu/Workspace/oh-my-moda log -1 --format=%h` 與 `wc -l`）；Read 本單與 `handoff/BOOT-pm.md` 之 BOOT-2 段。
2. `git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b BOOT-2-swe-1061 /home/ubuntu/Workspace/oh-my-moda-wt/BOOT-2-swe-1061 develop`；cd 進去。
3. `rg -n "Agent::run|register_tool|FsTool|BashTool" crates/ | head -50` 盤點現有接線，規劃最小改動。
4. 實作 Scope 1–3；測試（AC 1–5）一律假端點。
5. 報告 `docs/test-reports/BOOT-2.md`、`docs/qa/BOOT-2.md`。
6. commit（訊息含 `BOOT-2`）→ `git rebase develop` → `git -C /home/ubuntu/Workspace/oh-my-moda-wt/develop merge --ff-only BOOT-2-swe-1061` → 清理 worktree/分支。
7. 回覆 wD:pT：git log -1、測試摘要、AC 逐項狀態。不要 prompt 其他 pane。

**Notes:** 不載入任何 skill；不 prompt 自己；main tree 不提交；develop 只收 ff；禁止 revert/reset；BOOT-3 範圍不碰。
