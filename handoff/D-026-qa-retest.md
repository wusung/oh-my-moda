# D-026 補測（lead → qa）

- 建立：2026-12-20 lead（依 PM 要求：前次 docs/acceptance/D-026.md 四條全 ⏭，部署 ea688b711 已過期）
- 部署：ommd 0.8.0-rc.4（ad6ab4dfb）
- 驗收檔：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-026.md
- 腳本：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-026.sh（更新後 commit 在 main）
- 實作依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/app.rs 的 `require_task_match`／`task_from_cwd`

## Steps

1. Bash：`timeout 60 ommd --version </dev/null 2>&1 | head -200` → 證據：含 `0.8.0-rc.4`；不是就停下回報。
2. **#4 黑箱（主項）**：Edit D-026.sh 加入以下案例（HOME 隔離到暫存目錄、`OMMD_SESSIONS_DIR` 指向沙盒目錄；每個 ommd 呼叫 `timeout <s> … </dev/null 2>&1 | head -200` 或分別擷取 stderr／exit code）：
   - 種子會話：在沙盒 `OMMD_SESSIONS_DIR` 放一個會話，JSON 欄位格式同 /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-101.sh 的種子，`task=SA-001-swe-ommd`。
   - 不符組：在路徑含 `SA-204-swe-ommd` 的工作目錄執行 `ommd --session-id <id> -p hi` 以及 `ommd --continue -p hi`，斷言 **exit=2**、stderr 含 `Error`，且**沒有發出模型請求**（設不可達 proxy／假端點並確認 0 次請求）。
   - 對照組：在路徑含 `SA-001-swe-ommd` 的工作目錄，同兩條指令要能正常進入（不因 task 檢查被拒；可接受因假端點而失敗，但 stderr 不得是 task 不符的錯誤、exit≠2 或錯誤訊息明顯不同）。
   - Bash 執行 D-026.sh → 證據：貼實際輸出。
3. **#1／#2**：不在本機編譯。以含 f69d92fff 的 rc.4（release/v0.8.0 @ ad6ab4d）CI run 50540180476 的 **build-test job** 結果為證：`gh run view 50540180476 --json jobs --jq '.jobs[]|{name,conclusion}'` → 證據：貼 run id 與 build-test 的 conclusion（比照 D-025；整體 conclusion 因 windows-build〔D-040〕為 failure，照實寫明，不影響本條判定）。先 `git -C /home/ubuntu/Workspace/oh-my-moda merge-base --is-ancestor f69d92fff ad6ab4dfb && echo IN` 確認 f69d92fff 在 rc.4。
4. **#3**：`git -C /home/ubuntu/Workspace/oh-my-moda show -s f69d92fff` → 證據：貼 commit 訊息全文，核對含 `D-026` 與 `Co-Authored-By:` 結尾行。
5. Edit 驗收檔：在檔尾追加「## 重驗 2026-12-20 rc.4（ad6ab4dfb）」一節，4 條逐條 ✅／❌／⏭＋證據；最後一行 `QA 實測：PASS／FAIL（待 PM 判定）`。
6. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda commit -m "qa: D-026 rc.4 補測（#4 黑箱 fail-closed、#1/#2 CI、#3 commit 訊息）" -- /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/D-026.md /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/D-026.sh` → 證據：commit hash。
7. 在本檔 Reply 區寫結果與 commit hash，通知 PM（wD:pW）判定。不改 backlog。

## Reply

**Done（qa，2026-12-20 05:55）：** commit `a35d82f9093b655a96ec50c07af391cfd1e7e2e4`（驗收檔 `## 重驗 2026-12-20 rc.4（ad6ab4dfb）` 與 D-026.sh），措辭修正 commit 見下行。驗收檔最後一行：`QA 實測：FAIL（待 PM 判定）`。`ommd --version` → `oh-my-moda-cli 0.8.0-rc.4`；f69d92fff 在 rc.4 內（IN）。
- #1 ✅／#2 ✅：CI run 50540180476，`build-test=success`，nextest `1181 tests run: 1181 passed, 1 skipped`，doctest 全部 ok。整體 `conclusion=failure` 只因 windows-build（D-040）。
- #3 ✅：`git show -s f69d92fff`，標題含 `D-026:`，結尾 `Co-Authored-By: Claude Code <noreply@anthropic.com>`。疑點：實際修改程式的 1ef27b8bf，結尾行少了 `>`（`…anthropic.com`）。
- #4（黑箱，假端點計算請求數，HOME／sessions 都在沙盒內）：
  - 4a ✅：在 SA-204 目錄 `--session-id <task=SA-001 會話> -p hi` → rc=2，`Error: session task Some("SA-001-swe-ommd") does not match current worktree task Some("SA-204-swe-ommd")…`，模型請求 0 次。
  - **4b ❌**：在 SA-204 目錄 `--continue -p hi`（會話 cwd 相同、task=SA-001）→ **rc=1**、`Error: no recent session to continue`，模型請求 0 次。原因：`most_recent_for_cwd` 挑選時已用 `task_compatible` 過濾掉不符的會話，`--continue` 走不到 `require_task_match`。仍是 fail-closed，但 exit code 與訊息都不符 AC 和 PR #305 寫的 exit(2)。要改實作還是改 AC，請 PM 判定。
  - 4c ✅：對照組在 SA-001 目錄，兩條指令都是 rc=0、正常 loaded、取得假端點回覆。
  - 觀察（非 AC）：`--session-id` 被拒前，`load_or_create` 已把會話的 `runs` 加 1、`last_used_unix` 也更新。
- 真實 `~/.ommd`／`~/.claude` 設定檔的 metadata 前後相同。
措辭修正 commit：`c0752d134b636ecdb9b6470c1ae2a065edfee3ba`
