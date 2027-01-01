# D-439 第 1 段：ommd 自己的寫入不得讓執行中沙箱的保護失效

**Task ID:** D-439（第 1 段）
**From:** lead（triage 擬稿）　**To:** swe-<n>
**優先度：** High（安全）
**前置：** D-375 合入 main。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-439-swe-<n>`（`<wt>`，從含 D-375 的 main 開出）

## 範圍

正本：`/home/ubuntu/Workspace/oh-my-moda/handoff/SANDBOX-rename-unmask-lead.md` 的 Lead 定案。本段只消除 ommd 造成的觸發，**不算修好 D-439**。
D-375 已把既有檔案的寫入改為 `file_update::in_place::overwrite`，本單補剩下的缺口，沿用其鎖定與失敗復原。

## 寫入點盤點（讀碼，main；`<wt>/oh-my-moda/crates/`）

- **D-375 已改：** `config/file_update.rs`（`~/.ommd.json`、信任清單、`~/.claude.json`）、`config/local_rules.rs`、`cli` 的 `mcp/config/entry_edit.rs`、`mcp/session_load/local_choices.rs`、`auto_mode/reset.rs`、`plugin/state.rs`、`hook_notice.rs`、`agent/auth/store.rs`、`tool/notebook_edit.rs`。其中 `auth/store.rs`、`local_rules.rs`、`entry_edit.rs`、`local_choices.rs` 仍有建檔競態。
- **不需改**（目標未保護、整個目錄唯讀或隱藏、或本身就是保護機制）：會話資料、`accept_program.rs`、`worktree_access/state.rs`、`sandbox/{registry,placeholder,restore}.rs`、`rm_guard/install.rs`、外掛安裝與範本、`install.rs`、`update/replace.rs`、`auth/store.rs:43` 的一次性搬移刪除。
- **仍要改：** 下列做法 2～5。

## 做法

1. **佔位鎖衝突（lead 定要不要退回 D-375）：** 佔位檔持有 `flock` 共享鎖（`sandbox/placeholder.rs` 約 165、182、198），`overwrite` 取排他鎖（`file_update/in_place.rs` 約 29、69-75），寫到佔位檔會等逾時後回 `TimedOut`；改名寫入原本會成功。讀碼推定、未執行。觸發例：`.claude/` 存在但無 `settings.local.json`，命令執行中選 `don't ask again`。修法須同時保住：寫入者互斥、佔位持有者不擋寫入。先寫重現測試，做法寫進 Reply 審查後再改。
2. **建檔競態：** `overwrite` 回 `false` 之後的 `persist`／`rename` 改為不覆蓋建立（`persist_noclobber` 或 `hard_link`），遇 `AlreadyExists` 回頭呼叫 `overwrite`（上列四處）。
3. **`.git/config`**（`agent/tool/exit_worktree_tool/branch.rs` 約 94，`git config --remove-section` 是改名寫入）：比照 git 持有 `config.lock`；複製到暫存檔、以 `git config --file <暫存檔>` 修改，再用 `overwrite` 寫回。`config.lock` 已存在時照現行錯誤處理。git 一律走 `repo_git`。
4. **`--fix`**（`agent/code_review/fix.rs` 約 64，`git apply` 可能重建受保護檔）：套用前以 `git apply --numstat -z` 取目標；含沙箱受保護路徑（含改名來源）就整份拒絕並列檔名。清單取自 `sandbox/policy.rs`，不另抄。
5. **`token.json` 登出**（`cli/commands/setup_token.rs` 約 166）：改用 `overwrite` 寫成 `{}` 不刪檔。先確認所有讀取端視同未登入；回傳移除數語意不變。
6. 重跑 `rg 'persist\(|fs::rename|remove_file'`，核對 D-429、D-433 合入後新增的寫入點；`git worktree add -b` 是否寫 config 實測確認。結果列在 Reply。

## 必過測試（前綴 `d439_`，真 `bwrap`，對照只差一個條件）

| 斷言 | 對照 |
|---|---|
| `.claude/` 存在、無 `settings.local.json`，命令執行中儲存規則：成功、10 秒內完成、命令仍寫不到 | 沒有執行中命令：同樣成功 |
| 同情境改 `mcp add --scope local`，`~/.ommd.json` 原本不存在 | 檔案原已存在 |
| 兩個寫入者同時寫同一檔：結果是其中一份完整 JSON | 單一寫入者 |
| 判定不存在與建立之間出現佔位：inode 不變、內容寫入（單元測試） | 沒有佔位：正常建立 |
| 命令執行中移除 worktree 分支區段：`.git/config` inode 不變、命令仍寫不到、區段已移除 | 沒有該區段：檔案不變 |
| `--fix` patch 含 `.claude/settings.local.json`：拒絕、工作樹不變 | patch 只含一般檔：套用 |
| 命令執行中登出再存 token：命令讀不到 | 同一命令讀得到 HOME 一般檔；登出後為未登入 |

每項先在修正前確認失敗；不會失敗的回報實際結果。CI 上確認是執行通過，不是 `SKIPPED`。

## 原地寫入的風險（寫進 `<wt>/docs/notes/swe/D-439.md`）

- 不持鎖的讀取端可能讀到新舊混合內容（憑證庫、外掛註冊檔會重讀；其他讀取端逐一列出行為）。
- 寫入中被殺或斷電留下不完整的設定或憑證檔，沒有備份；磁碟滿時寫回舊內容也可能失敗。
- 硬連結的其他名稱一起改變。
- 任何能開檔的行程可佔住鎖（含沙箱內唯讀開啟），主機端等逾時後失敗。

## 限制

- 擋不了第三方工具（編輯器、`git checkout`、Claude Code）；`docs/usage.md` 維持此聲明。第 2 段另案。首次建立原本沒有佔位的檔（D-361 首次登入）不在本單。
- 隔離 HOME、假憑證；不讀真實 `~/.ssh`、`~/.claude`、`~/.ommd`、`~/.config`。
- 本機只跑 `cargo-limit.sh check` 與 `module_lint.py`；不跑 `cargo test`／`cargo build`，不執行 `task_pr.py`、不合併；不用 `git add -A`、`git stash`、`git reset --hard`。commit 以 `D-439:` 開頭。
- 結果寫在 `## Reply` 之後（`###` 標題），通知 lead，停下等審查。

## 派工前確認（lead）

1. 佔位鎖衝突退回 D-375 修（triage 建議，避免退步進 main），或併入做法 1。
2. `--fix` 取整份拒絕，或只寫進限制。
3. `token.json` 登出是否納入（刪除重建是同一效果的延伸）。
4. D-435（`purge` 改名寫 `~/.claude.json`）預期由 D-375 解掉，合入後請 pm 驗收。

## Reply

### Lead 定案（2027-01-01）

1. 鎖衝突退回 D-375 修，修法見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-375-lead.md` 最後一節。本單刪除做法 1；測試表第 1 列保留為回歸測試。
2. `--fix` 含受保護路徑時整份拒絕並列出檔名。
3. `token.json` 登出納入。
4. D-435 於 D-375 合入後由 lead 請 pm 安排驗收。

由 swe-20262792 在 D-375 修好後接著做，分支從 D-375 分支疊加。

### swe-20262792（2027-01-01）：第 1 段執行結果

工作在 `/home/ubuntu/Workspace/oh-my-moda-wt/D-439-swe-20262792`（分支 D-439-swe-20262792，疊加 D-375 `e9459c4ea`），commit `dda4e1b25b`（前綴 `D-439:`）。

**已改（導單做法 2～5；做法 1 已由 D-375 修好，本單刪除）：**
- `in_place::write`（`crates/oh-my-moda-config/src/file_update/in_place.rs`）：既有檔原地寫入；建立時 `persist_noclobber` 不覆蓋，期間若出現佔位（沙箱）則改為原地寫入。新檔權限取 `permissions`/`created`，否則 umask。
- `auth/store.rs`、`local_rules.rs`、`entry_edit.rs`、`local_choices.rs`、`plugin/state.rs`：改用 `in_place::write`，移除 temp＋rename，消除建檔競態。
- `exit_worktree_tool/branch.rs`：持 `config.lock`，在沙箱內唯讀的狀態目錄副本上以 `git config --file` 修改，再用 `overwrite` 寫回 `.git/config`；`config.lock` 已存在時照現行錯誤處理；`git worktree add` 一律 `--no-track`。
- `code_review/fix.rs` + `code_review/git.rs`：`--fix` patch 由 stdin 餵入，不落檔；套用前以 `git apply --numstat -z` 取目標；含沙箱受保護路徑（含改名／複製來源）整份拒絕並列檔名（`sandbox::protects`，清單來自 `sandbox/policy.rs`，未另抄）。
- `setup_token.rs`：登出原地寫成 `{}`，不刪檔；回傳移除數語義不變（0/1）；讀取端視 `{}` 為未登入。

**測試（前綴 `d439_`，真 `bwrap`，CI 上執行通過，非 `SKIPPED`）：**
- 紅樹（`D-439-red`，僅測試、無修正）：`d439_exit_worktree_keeps_the_git_config_protected`（`.git/config` inode 改變）、`d439_logout_keeps_the_token_hidden`（刪檔）、`d439_fix_refuses_protected_paths`（未拒絕）、`d439_the_config_is_rewritten_in_place`（未持鎖原地寫）皆 FAILED；`d439_mcp_add_creates_over_a_placeholder` PASS（不涉修正）。
- 綠樹（有修正）：cli `d439_` 3 passed（run 53031239493）、agent `--lib` `d439_` 2 passed（run 53030548871）、config `--lib` `d439_` 3 passed（run 53031743929）。

**module_lint：** OK 1671；`cargo-limit.sh check -p oh-my-moda-config -p oh-my-moda-agent -p oh-my-moda-cli --tests` 通過。

**D-6 rg 核對：** `rg 'persist\(|fs::rename|remove_file'` 非測試／非沙箱內部的產品寫入點僅 `auth/store.rs:45`（一次性遺留移除，導單豁免），其餘皆為 sandbox 內部操作，不影響主機端保護。導單列出的四處建檔競態寫入點（auth/store、local_rules、entry_edit、local_choices）已消除；plugin/state 亦改用 `in_place::write`。

**原地寫入的風險**已寫進 `/home/ubuntu/Workspace/oh-my-moda-wt/D-439-swe-20262792/docs/notes/swe/D-439.md`（外層 docs/，不進 git）。

請 lead 審查；審完後我停下，不開 PR、不合併、不移除 worktree。
