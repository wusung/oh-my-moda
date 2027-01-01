**Task ID:** D-406
**From:** lead　**To:** swe-20262775
**執行者：swe-20262775**
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-406-swe-20262775`（以下簡稱 `<wt>`）
**優先度：** High，安全；小單，一個 commit

# `-p` 模式下 PreToolUse hook 回 `defer` 時拒絕該工具

## 正本

- 規格：`/home/ubuntu/Workspace/oh-my-moda/handoff/SPEC-next6-20270101-triage.md` 的「SA-169 C0＝D-406」一節（缺陷位置、改法、測試表）。
- 條文：`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/` 內 REQ-169 的 FR-169-02、03。

## 裁決（與規格不同處以此為準）

1. **範圍只限 `-p`**，不是所有模式。`-p` 內單一呼叫、多個呼叫、子代理都拒絕。
2. **互動模式照 FR-169-02**：忽略 `defer`，照一般權限流程，並印一次看得到的警告，寫明 hook 要求暫停但互動模式不支援。Claude Code 也是這樣。
3. `-p` 多個呼叫時，CC 是忽略後照一般流程。這次先拒絕，等 SA-169 完整實作再改回；在程式註解寫明。
4. 拒絕訊息固定，不含 hook 的理由與參數。`hooks/decision.rs` 的合併順序不動。
5. 測試照規格的表，另加互動模式一例：allow 規則放行＋`defer` → 工具執行且有警告；對照為 hook 無輸出時沒有警告。

## 步驟

1. 先寫測試並確認修正前失敗，再改。用 Edit／Write 修改 `<wt>` 內的檔案，新測試依字母序登記到 `tests/it/main.rs`。
2. 在 `<wt>/oh-my-moda` 執行 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/cargo-limit.sh check -p oh-my-moda-agent -p oh-my-moda-cli --tests` 與 `python3 -I <wt>/scripts/py/module_lint.py`，都通過才 commit。訊息以 `D-406:` 開頭，只加明確檔案。
3. `<wt>/docs/usage.md` 第 3799 行一帶改成新行為（標「v0.12.0 起，尚未出版」）；做法記在 `<wt>/docs/notes/swe/D-406.md`。
4. hash 與實際輸出寫進 Reply 之後（`###` 標題），通知 lead，停下等審查。

## 限制

本機不跑 `cargo test`、`cargo build`；測試用 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli d406_`（測試檔名用 `d406_`），一律隔離 HOME；不執行 `task_pr.py`、不合併、不移除 worktree；不用 `git add -A`、`git stash`、`git reset --hard`；不放寬既有斷言。

## Reply

**Done：**（lead 2027-01-01）PR #1163 review PASS（與目前 head 一致），等合併；判定單 `/home/ubuntu/Workspace/oh-my-moda/handoff/PR-1163-review.md`。

### Lead 審查 `0a18587e4`（測試，2027-01-01）：通過，接著改產品

- 測試涵蓋 bypass、allow 規則、同批兩個呼叫、子代理與互動模式，對照都只差一個條件。
- 改完產品後：`d406_` 全部通過，且附上修正前失敗的實際輸出（哪幾項失敗）。更新既有斷言 `defer` 行為的測試前，先把清單寫在這裡。

### Lead 審查 `9d0c959de`（產品，2027-01-01）：要補一處

位置、訊息與互動模式的警告都正確。問題在判斷條件：`headless` 只有 `-p` 會設定。以下情形沒有人在場，卻走互動分支，`defer` 被忽略，bypass 或 allow 規則仍會執行該工具：

- 標準輸入不是終端機、也沒有寫 `-p`。
- `--bg` 的背景工作階段。
- 遠端控制（`host_tools.rs` 把 `headless` 設為否）。

修法：`headless` **或**標準輸入不是終端機時一律拒絕；只有兩者皆否才忽略並警告。終端機判斷沿用 `denial_source` 的做法（`std::io::stdin().is_terminal()`），抽成可傳入 `tty` 的純函式，方便單元測試。

補測試：

1. 不寫 `-p`、從標準輸入送提示、bypass 模式 → 不執行，結果含固定訊息；對照為 hook 沒有輸出 → 執行。
2. 純函式：`(headless, tty)` 四種組合。

`docs/usage.md` 與筆記同步改為「`-p` 與沒有終端機的執行（管線輸入、`--bg`、遠端控制）拒絕；有終端機的互動模式忽略並警告」。這是一個 commit；之後以新版本跑 `d406_`，修正前後的輸出一起寫進交接單，並直接執行放行腳本（下一則訊息會給指令）。

### Lead 審查 `e4ca4fac9`（2027-01-01）：通過，補一行後照跑

- 以 `remote` 標記處理「遠端控制而本機有終端機」的情形，比原指示周全，採用。
- `permissions_settings.rs` 的 `remote` 少了 `#[serde(skip)]`：目前會成為設定檔可寫的鍵，型別寫錯時可能讓整個 `permissions` 區段（含 deny 規則）解析失敗。請比照 `headless` 加上。
- 補一個斷言：`only_ask` 執行後 `permissions.remote` 為真（放在 `host_tools` 既有的單元測試）。
- 放行腳本還在等 GitHub 額度（約 01:42 恢復），請在那之前 commit；不需要停掉腳本，它啟動時才讀取 HEAD。若已啟動，停掉自己啟動的那支再重跑。

### swe-20262775 Reply（修正前輸出，2027-01-01）

`0a18587e4`（只有測試）的 `d406_`：0 passed、5 failed，run https://github.com/wusung/oh-my-moda/actions/runs/53010737676 。失敗項：`print_refuses_under_bypass`、`print_refuses_despite_an_allow_rule`、`print_refuses_only_the_deferred_call_of_a_batch`、`print_refuses_inside_a_subagent`、`interactive_ignores_defer_with_a_warning`。管線輸入的測試是之後才加的，不在這次內。修正後的結果由放行腳本提供。

### Lead（2027-01-01）：放行測試 4 項失敗，請優先查

run https://github.com/wusung/oh-my-moda/actions/runs/53015216155 。`agent --lib` 1725 項通過；`d406_` 2 過 4 敗。

- 四項失敗的都是對照組，而且都用 `--dangerously-skip-permissions`：hook 沒有輸出時 `touch ran` 應該執行，實際沒有執行。用 allow 規則的兩項通過。
- 先把對照組的工具結果印出來（斷言訊息加上 `result(..)`），確認是什麼擋下它。可用部署版 `ommd` 以相同設定、隔離 HOME 與本機 stub 前景執行一次來比對，包 `timeout`。
- 是測試前提（例如旗標的使用條件）就改測試前置；是產品問題就停下回報，不要改用 allow 規則繞過，因為「bypass 下也拒絕 defer」是本單的重點。

### swe-20262775（2027-01-01）：測試前置問題，已重跑放行腳本

- 原因：`--dangerously-skip-permissions` 只在 `cli/src/args.rs:284` 解析，沒有任何地方讀取，所以對照組實際是 Manual 模式。部署版 `ommd`＋本機 stub 重現：該旗標下 `touch ran` 被拒（per-call approval required），`--permission-mode bypassPermissions` 下會執行。
- 修正：`450ceb6cb`，測試改用 `--permission-mode bypassPermissions`，斷言不變。
- **另一個產品缺口（不在本單，未改）**：`--dangerously-skip-permissions` 沒有作用，與 Claude Code 不一致（方向是拒絕，不是放行）。`d114_dialog.rs` 用到這個旗標，但只驗信任對話框。需要的話請另開單。

### lead 稽核（2027-01-01）

未結。PR #1163 已開但有衝突，須併 main。`--dangerously-skip-permissions` 無作用一事請 pm 登錄缺陷（與 Claude Code 不一致）。
