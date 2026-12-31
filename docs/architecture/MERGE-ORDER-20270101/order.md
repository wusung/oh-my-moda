# 進行中分支的合併順序（2027-01-01）

作者：architect。基準：第一輪 main `8b049d5aa`，第二輪 main `e94d3d10d`。之後 main 只多了文件 commit，但部分分支的 HEAD 已因放行腳本併入 main 而改變。

**方法與限度：** 以 `git merge-tree` 做兩兩比對，再依建議順序模擬逐一合併（只寫暫存物件庫，沒有動任何 worktree）。沒有編譯，也沒有跑測試。模擬遇到衝突時帶著衝突標記繼續，所以衝突之後的步驟是近似結果。第一輪的合併樹跑過 `module_lint.py`，結果 `MODULE-LINT OK 1724`；`default.rs::run` 為 211 行（基準 215），`interactive_loop` 為 196 行（基準 197）。

## 1. 建議順序

同一組內可以同時測試；組內的合入先後只在「限制」欄有寫時才需要遵守。

| 組 | 分支 | 限制 |
|---|---|---|
| 0 工具 | #1123（降低 Actions API 用量）、#1113（合併前編譯檢查）先合；#1125、#1124、#1120、#1111、#1110 隨時 | 與產品分支沒有衝突 |
| 1 安全 | D-387、D-383、D-375、SA-203、D-382（含 D-385） | 彼此只有 `tests/it/main.rs` 的相鄰行衝突。D-387 先於第 2 組 |
| 2 權限判定 | SA-416、SA-415、D-346 | 沒有文字衝突，先通過測試的先合；後合的要加跑前面的篩選字（第 3 節） |
| 3 外掛與啟動 | D-366 → SA-384；D-358；最後 SA-050（`-swe-20262795`） | SA-050 與 D-382、D-358、SA-384 都有衝突，放最後只需解一次 |
| 4 接在第 3 組後 | SA-063、D-340、SA-346（#1122） | 都與 SA-384 有衝突 |
| 4 | SA-220 | 與 D-358 有衝突 |
| 5 互動層 | SA-396 → SA-357 → SA-420 PR 5a | SA-396 與目前 main 已有兩處衝突，可以先解 |
| 6 ChatGPT | SA-366（#1097）→ SA-366（`-swe-20262787`） | 後者疊在前者上；也排在 SA-116（#1108）與 D-390 之後 |
| 隨時 | D-275、D-331（#1126）、D-232、SA-116（#1108）、SA-420 PR 1、SA-427、D-390 | 沒有前置。SA-427 與 SA-415 在 `docs/usage.md` 衝突，後合者解 |

**D-346 不必等 SA-384。** 先前裁決把 D-346 排在 SA-384 之後；兩者沒有文字衝突，掃描也沒有找到共同修改的函式。

**不單獨合入：**

- `SA-050-swe-20262787`：commit 已全部在 `SA-050-swe-20262795`。
- `SA-366-swe-20262775`：commit 已全部在 `SA-366-swe-20262787`。
- `SA-053-swe-20262775`：已在 main。
- `D-312-swe-20262607`：落後 main 兩千七百多個 commit，模擬時 4 個檔有衝突。建議以目前的 main 重做。

**掃描時還沒有 commit：** D-372。它與 SA-384 都改 `cli/src/tools.rs`（不同函式），commit 後要再比對一次。

## 2. 文字衝突與解法

`tests/it/main.rs` 的衝突都是兩邊各加一行 `mod`，兩行都保留並依字母序排列，下表不列。

| 後合者 | 對象 | 檔案 | 解法 |
|---|---|---|---|
| SA-384 | D-366 | `cli/src/commands/plugin/state.rs` | 採 D-366：刪掉 `apply_plugin_redirects` 中建立新 `InstalledPlugin` 的分支。SA-384 在該分支加的 `mcp_notified: None` 一起刪 |
| SA-050 | D-382 | `agent/src/repo_git.rs` `command_at` | 條件用 SA-050 的（受限時走限制路徑），分支內容用 D-382 的（`ALWAYS` 與 `disable_config_hooks`）。兩條路徑都要停用 hook |
| SA-050 | D-358 | `cli/src/setup.rs` | 條件合併為 `blocked \|\| args.strict_mcp_config \|\| args.bare \|\| restricted::active()` |
| SA-050 | D-358 | `background/daemon.rs`、`background/trust.rs` | `keep_bare` 與 `keep_restricted` 的函式和呼叫都保留 |
| SA-050 | SA-384 | `cli/src/commands/plugin/hook_notice.rs` `mark_notified` | 簽章用 SA-384 的 `(names, field)`，第一行保留 SA-050 的 `restricted::check_write()` |
| D-340 | SA-384 | `cli/tests/it/d179_broken_settings_mcp.rs` | 保留 SA-384 新增的對照段落；D-340 的 `session` 多一個參數，該段兩個呼叫都要補第三個參數，否則編譯失敗 |
| SA-346 | SA-384 | `hooks/src/lib.rs` | 匯出清單取聯集：`create_data_dir` 與 `SessionEndInput` 都保留 |
| SA-220 | D-358 | `cli/src/commands/session/mod.rs` | SA-220 移除舊實作；D-358 在該段加的 `args.bare` 要確認新路徑仍會傳到 |
| SA-396 | 目前的 main | `cli/src/interactive/queued.rs` `submit` | 採 SA-396 的 `Unit` 版本，並保留 main `e1089c6d8` 的行為：整行模式留不住輸入時改印原文，通知只印一次 |
| SA-366（`-swe-20262787`） | D-390 | `model/src/chat_completions/client.rs` | 保留 SA-366 的憑證結構，錯誤改用 D-390 的 `ResponseError` |
| SA-366（`-swe-20262787`） | SA-116 | `cli/src/interactive/status_view.rs` | SA-116 移除了 `collect`；SA-366 的方案與帳號列移到新結構 |
| SA-366（`-swe-20262787`） | SA-366（#1097） | `agent/src/auth/chatgpt/test_server.rs`、筆記 | 同一任務的兩個版本，由原 swe 解 |
| SA-050、SA-063、SA-396、SA-427 | 先合入者 | `docs/usage.md` | 兩邊的文字都保留 |

## 3. 沒有文字衝突但必須重跑的組合

放行腳本會先併入 main 再測試，所以後合的分支測到的就是組合結果，前提是腳本含有對方的篩選字。下表是**後合者的腳本要補的篩選字**；「已有」是目前 `run.sh` 已列的。沒有註明 crate 的都在 `oh-my-moda-cli`。

| 組合 | 原因 | 要跑的篩選字 |
|---|---|---|
| D-387 × D-346 | 都改 `agent/src/loop_/permission_request.rs`。D-387 規定 `auto` 不得核准關鍵刪除，D-346 新增 hook 可以回答的情況 | D-346 補 `d387_`、`d183_`、`sa355_`（已有 `sa346_`、agent `--lib`） |
| SA-416 × D-387 × D-346 | SA-416 的標記工具必須由人核准；D-346 讓 `dontAsk` 與 `auto` 也執行 hook，hook 不得核准標記工具 | 後合者要有 `sa416_`、`sa346_`、`d387_` |
| SA-415 × D-346 | 都改 `agent/src/loop_/skill_call.rs` 的 `skill_permission` | 後合者要有 `sa415_`、`sa354_`、`sa346_` |
| D-375 × SA-050 | 都改 `save_registry`、`mark_notified`、`local_rules::add_allows`。模擬結果中 `check_write()` 在寫入之前，順序正確 | SA-050 補 `d375_` |
| D-375、D-366 × SA-384 | 登錄檔的寫入方式與欄位 | SA-384 補 `d375_`、`d366_` |
| D-382、D-358、SA-384 × SA-050 | 第 2 節的手動解衝突 | SA-050 補 `d382_`、`d385_`、`d358_`、`d359_`、`sa384_`、`sa348_`（已有 `d114_`、`d179_`、`d266_`） |
| D-366 × D-358 | 都改 `plugin/mod.rs` 的 `run` | 後合者要有 `d366_`、`d358_` |
| SA-384 × SA-346 | 都改 `default.rs::run` 與 `interactive_loop`；SA-346 把切換會話的函式改為 async | SA-346 補 `sa384_` |
| SA-396 × SA-346、SA-384 | 都改 `interactive_loop` | 後合者要有 `sa396_`、`sa346_`、`sa384_` |
| SA-427 × SA-415 | 都改 `agent/src/tool/agent.rs` | 後合者要有 `sa427_`、`sa415_` |
| SA-427 × D-390 | 都改 `agent/src/api_error.rs`，兩者各自判斷什麼是 API 錯誤 | 後合者要有 `sa427_`、`d390_`、`d216_`、`sa012_` |
| SA-416 × SA-420 PR 1 | 都改 MCP 的送出與取消 | 後合者要有 `oh-my-moda-mcp` 全部、`sa416_`、`sa420_` |
| D-358 × SA-220 | 裸模式傳到背景會話 | SA-220 補 `d358_` |
| D-375、D-366、SA-050 × SA-063 | 移除外掛時寫登錄檔 | SA-063 補 `d375_`、`d366_`、`sa050_` |
| D-390、SA-116 × SA-366（`-swe-20262787`） | 第 2 節的手動解衝突 | 要有 `sa366_`、`d390_`、`sa116_`、model `--lib` |

## 4. 減少重跑

**4.1 main 只多文件時不要重測。** 放行腳本在 main 有任何新 commit 時就併入，HEAD 因此改變；通過紀錄綁定 HEAD，全部測試重來。D-346 的紀錄已出現兩個不同的 HEAD。盤點時，15 個分支落後 3～163 個 commit，其中改到程式的是 0 個。

建議把腳本的併入條件改成「main 有新的測試輸入」：

```bash
INPUTS=(oh-my-moda docs/usage.md)
B=$(git merge-base main HEAD)
if git diff --quiet "$B" main -- "${INPUTS[@]}"; then
  echo "main 只多了文件，不併入"
else
  git merge -q --no-edit main > "$D/merge.log" 2>&1 || { git merge --abort; stop "併入 main 有衝突"; }
fi
```

- `docs/usage.md` 要列入，因為 `cli/tests/it/d330_providers.rs:36` 會讀它。
- `oh-my-moda/` 內也有需求文件與驗收腳本。要再減少重跑，可縮小為 `oh-my-moda/crates`、`oh-my-moda/Cargo.toml`、`oh-my-moda/Cargo.lock`、`oh-my-moda/.cargo`；上面「0 個」就是用這個範圍算的。
- 只有 `docs/usage.md` 改變時，只需重跑 `d330_`。

**4.2 `tests/it/main.rs` 自動取聯集。** 在 repo 根目錄加 `.gitattributes`：

```
oh-my-moda/crates/*/tests/it/main.rs merge=union
```

放行腳本在本機併入 main 時就不會因相鄰的 `mod` 行停下。已在暫存 repo 以兩個分支各加一行試過，兩行都保留。限度：GitHub 網頁端的合併是否採用這個設定沒有驗證；有人刪除或改名 `mod` 行時，聯集會把舊行留下，由編譯檢查發現。
