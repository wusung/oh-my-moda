**Task ID:** D-067
**PR:** #517 https://github.com/wusung/oh-my-moda/pull/517
**分支：** D-067-swe-20262013
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262013
**Head：** 1f105a24cd60bd44def63d1f24d0f219593167a6
**標題：** D-067: default／acceptEdits／plan 下工作目錄外讀取需核准（對標 CC）
**開立：** task_pr.py 2026-12-20 17:19:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-067
**分支：** D-067-swe-20262013
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-067-swe-20262013

## 本次修正（2026-12-20 swe-20262021，CI run 50604594875 FAIL job=scripts-e2e）
- 唯一失敗：`test_swe_facts_multi_wt.MultiWorktree.test_bash_swe_wt`。**非本任務缺陷，未改程式**：
  - 本分支未改 `scripts/`；分支 head 單獨跑該測試 3/3 OK。
  - PR CI 跑在「head＋main」merge ref。main `b521c5a9e` 讓 `blocker_backport.py` `import task_ids`，`4722ed186` 的測試暫存 repo 未複製 `task_ids.py` → `ModuleNotFoundError: No module named 'task_ids'`（以 `git archive main scripts` 實跑重現）。
  - 修正已在 `pr/swewt-test-taskids`（`9059969fb`，尚未合入 main）；依範圍規則不在本單重複修。該 PR 合入 main 後重跑 CI 即可。
- 本次 commit 只有筆記 `docs/notes/swe/D-067.md`。

```
1f105a24c D-067: 記錄 CI scripts-e2e 失敗根因（main 既有：test_swe_facts_multi_wt 未複製 task_ids.py，修正在 pr/swewt-test-taskids）
496a58ac1 D-067: default／acceptEdits／plan 下工作目錄外的讀取改為需核准
```

### 本輪本機驗證
- `cargo check --workspace --tests`：`Finished dev profile ... in 20.35s`
- `cargo test --workspace --no-fail-fast`：128 個 test binary，1678 passed／16 failed。
  - 14 個同前輪既有 FAIL（sa104 1、sa133 5、sa202 2、sa202_interactive_tools 1、d060_max_tokens cli 3＋model 2）。
  - `commands::plugin::install::tests::run_install_commands_aggregates_any_failure`：單獨跑 2/2 通過；`sa201_bracketed_paste_10_lines_submitted_once_in_full`（PTY，`prompt never appeared`）：單獨跑 1/2 通過。皆屬負載下不穩定，不涉讀取權限程式碼。

---
（以下為原 PR 說明）

## 摘要
D-067：default（manual）／acceptEdits／plan 模式原本對 read／glob／grep 不看路徑一律放行，模型可不經核准讀取 cwd 外任意檔案。改為只有工作目錄（cwd＋`permissions.additionalDirectories`）內自動放行，範圍外回 Prompt，訊息對標 CC：`ommd requested permissions to read from {path}, but you haven't granted it yet.`；`-p` 無 handler 時照既有流程拒絕。

## Lead 裁決逐條對應
1. `ToolClass::ReadOutsideWorkingDirs(PathBuf)`（`permission.rs`）；`scope::classify_read(tool_name, args, cwd, home)` 放 `permission/scope.rs`（149 行，未達 200，不開 `scope/read.rs`）；`classify_tool` 的 read/glob/grep 分支只改成呼叫它。簽名多 `home`：用於展開 `~`（`classify_tool` 原本就有），無 home 時 `~` 開頭 fail-closed 視為範圍外。
2. 路徑參數：read `path`（相容 `file_path`）、grep `path`、glob `path`，無 `path` 時取 pattern 第一個含 `*?[{` 元件之前的目錄（`glob_base`）；沒帶路徑＝cwd。相對 pattern 也套用（`../x/*` 視為範圍外），比裁決更嚴。範圍判斷沿用 D-066 `within_working_directories`／`resolve`（symlink canonicalize、`..` 正規化、解析失敗 fail-closed）。
3. 模式矩陣：Manual／Plan 改呼叫 `scope::read_allow_or_prompt`、AcceptEdits 的 `accept_edits_decision` 加分支 → 範圍外 Prompt；Auto／BypassPermissions Allow、DontAsk Deny（未改）；範圍內維持 Allow。`-p` default 模式下 `loop_/d009_manual_reason.rs` 原本會把原因改寫為 `per-call approval required`，改為 `ommd requested permissions to …` 開頭的原因原樣保留，模型才看得到 CC 訊息。
4. 規則優先序不變：deny／denyRead 優先；`Read(/etc/**)` allow 命中照放行（測試 h）。
5. **`--add-dir` 旗標不在本單，屬 SA-015（Pending）**：本單只用 `block::working_directories` 現有集合（cwd＋additionalDirectories）；SA-015 把旗標值併進這個集合後即自動生效。
6. `--help`：help.rs PERMISSIONS 段新增「Reads outside the working directories」小節、plan 段補「工作目錄內」；`--permission-prompts auto` 說明（help.rs、args.rs、setup.rs）把「reads are never isolated」改為「auto prompts 會自動核准 cwd 外讀取的提示」。

其他：`decide()` 由 108 行降到 100 內，`scripts/module-baseline.json` 以 `--write-baseline` 移除該項（只下修）。`loop_/tests.rs::test_permission_checking` 的 3 行舊斷言（Manual／AcceptEdits／Plan 讀 /tmp/x → Allow，即本缺陷行為）原地改為 requires_prompt（淨行數 0，該檔在基準上限）。

## 測試
- `crates/oh-my-moda-config/src/permission/scope/read_tests.rs`（10）：(a) 三模式讀 /etc/hostname → Prompt＋CC 訊息；(b) cwd 內／未帶路徑 → Allow；(c) additionalDirectories；(d) Auto／Bypass Allow、DontAsk Deny；(e) glob `/etc/*.conf` 範圍外、`src/**/*.rs` 範圍內；(f) grep `../`；(g) symlink（檔案＋目錄）；(h) allow 命中放行、deny 仍優先；`file_path` 鍵；`~` 無 home fail-closed。
- `crates/oh-my-moda-cli/tests/d067_read_outside_cwd.rs`（2，127.0.0.1 stub＋假 token）：`-p` 在預設／default／acceptEdits／plan 下 read /etc/hostname，tool_result 含 `requested permissions to read from` 與路徑；cwd 內 read 正常回內容。

## 步驟 7 輸出
- `cargo check --workspace --tests`：`Finished dev profile ... in 4.79s`
- `cargo test --workspace --no-fail-fast`：128 個 test binary，1678 passed／16 failed。
  - 14 個既有 FAIL（`no model configured`，D-064 造成）：MAIN-CI-fail-b3edeebdc874 範圍的 sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1；D-060 Redo 範圍的 d060_max_tokens（cli 3＋model 2）。本單未修。
  - 2 個 `d018_input_echo`（PTY 互動測試，不涉工具呼叫／權限）：兩次全量失敗的子測試不同（`prompt never appeared`／逾時），單獨跑 4 次皆 4/4 通過，屬負載下時序不穩定。
  - 本單新增 12 個測試全數通過；`oh-my-moda-agent --lib` 347 passed。
- `python3 -I scripts/py/module_lint.py`：`MODULE-LINT OK 443`

## 注意
- tests/acceptance/ 未改；依賴 cwd 外讀取的 4 支驗收腳本由 lead 另交 qa。


🤖 Generated with [Claude Code](https://claude.com/claude-code)
