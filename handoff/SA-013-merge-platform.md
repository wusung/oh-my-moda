**Task ID:** SA-013
**PR:** #470 https://github.com/wusung/oh-my-moda/pull/470
**分支：** SA-013-swe-20261930
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-013-swe-20261930
**Head：** 6ccf73778b6080e508cc3df7e2273e0b6c0db5be
**標題：** Redo 實作 --allowed-tools／--disallowed-tools 工具允許清單
**開立：** task_pr.py 2026-12-20 09:29:25（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-013（Redo：PM 2026-12-20 更正判 ACCEPTANCE FAIL，實作缺陷）
**分支：** SA-013-swe-20261930
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-013-swe-20261930
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-013-swe-20261930.md
**REQ：** oh-my-moda/docs/requirements/sa/REQ-013-tool-allowlist.md（交接單寫的 REQ-013-model-selection.md 是同編號的另一份文件；驗收檔與 PM 判定都指向 tool-allowlist）

```
6ccf73778 SA-013: Redo 實作 --allowed-tools／--disallowed-tools 與 settings allowedTools／disallowedTools
```

## 逐條對應退回原因（驗收檔最後的 PM 判定段）

| 退回項目 | 修正 |
|---|---|
| CLI 沒有 `--allowed-tools`／`--disallowed-tools`（unexpected argument） | `args.rs` 新增兩個旗標，別名 `--allowedTools`／`--disallowedTools`，可重複指定；依逗號／空白切分，括號內不切（`"Bash(git *) Edit"` 切成兩項） |
| 要支援 `Bash(git *)` 這類規則 | 清單項目就是權限規則，併入 `permissions.allow`／`deny`，由既有權限閘門（`loop_.rs::permission_gate`，deny > ask > allow）在工具執行前套用 |
| settings 的 allowedTools／disallowedTools 沒有讀取點 | `Settings::from_file` 解析頂層 `allowedTools`／`disallowedTools`（也接受 snake_case；字串或陣列都可），與 CLI 清單合併後生效（新模組 `oh-my-moda-config/src/tool_rules.rs`） |
| 未知工具：給警告但繼續執行 | 無效項目印 `ommd: warning: --allowed-tools: ignoring 'InvalidTool': 未知工具…` 到 stderr，不套用該項，程式繼續執行 |
| 要能顯示目前的允許／拒絕清單（AC-05） | 互動模式 `/permissions` 開頭加兩行清單；`--print "/permissions"` 在本地印出清單與規則，不送模型 |

另外：
- 裸名 deny（例：`--disallowed-tools Bash`）會把該工具從送給模型的工具清單移除（`--print` 與互動模式都是），對齊 Claude Code「removed from the model's context」。
- 沒有明確指定 `--tools`／settings.tools 時，允許清單點名的內建工具會一併開放（ommd 預設只開 bash；`--allowed-tools Edit` 時要能真的用到 Edit）。

## 驗收條件對應（tests/sa013_tool_allowlist.rs，127.0.0.1 mock、隔離 HOME）

- AC-013-01：`--allowed-tools "Bash,Edit"`：模型呼叫 bash `touch` 時檔案有建立（`--print` 預設拒絕，這裡是靠 allow 放行）；送給模型的 tools 含 bash 與 edit。對照組：不帶旗標時同一呼叫被拒，檔案沒有建立。
- AC-013-02：`--disallowed-tools Bash`：送給模型的 tools 不含 bash，其他工具照常。
- AC-013-03：`--allowed-tools "Bash(git *)"`：非 git 命令（`touch`）被拒。**語意說明：** `--allowed-tools "Bash(git *)" --disallowed-tools "Bash"` 依 Claude Code 規則 deny 優先，Bash 整個被拒並移除。AC-03 原文「只允許 git 開頭」與 FR-013-03「先套允許清單再移除拒絕清單」不一致，依 AGENTS.md 產品原則「對標 Claude Code」以 CC 語意為準，請 PM 據此修正 AC-03 的預期（要測「只放行 git」，請單獨用 `--allowed-tools "Bash(git *)"`）。
- AC-013-04：`--allowed-tools "InvalidTool"`：stderr 有警告，exit 0，模型回覆照常輸出。
- AC-013-05：`ommd -p "/permissions" --allowed-tools "Bash(git *) Edit" --disallowedTools Write`：stdout 印出兩行清單，沒有送 request 給模型。
- settings 檔 `{"disallowedTools":["Bash"]}`：bash 被移除。
- `--help` 列出兩個旗標。

## 驗證

- `cargo check --workspace --tests`：Finished，無 error。
- `cargo test --workspace --no-fail-fast`：passed 1459、failed 5。5 個失敗都是 PTY 時序測試（`d018_input_echo` 3 個、`sa201_paste_collapse` 2 個，都是約 20 秒逾時），單獨重跑 `cargo test -p oh-my-moda-cli --test d018_input_echo --test sa201_paste_collapse` 結果 `test result: ok. 4 passed` ×2，判定為整套測試負載下的時序不穩，不是本改動造成。
- `cargo test -p oh-my-moda-cli --test sa013_tool_allowlist`：`test result: ok. 9 passed`；`oh-my-moda-config` tool_rules 單元測試 7 passed。
- `scripts/py/module_lint.py`：MODULE-LINT OK；settings.rs 從 1520 降到 1514，已用 `--write-baseline` 下修基準。`default.rs::run`、`interactive_loop`、`register_effective_tools` 的行數沒有增加。

## 未做

- `agent`／`session`／`plugin` 等子命令路徑沒有接 CLI 旗標（這些路徑本來就沒有讀 `--permission-mode` 等權限旗標）；不在 PM 判定的 Redo 範圍內。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #470 409c3248d860b0d1fd2b6981554fea5023bbc812（pr_merge.py）
