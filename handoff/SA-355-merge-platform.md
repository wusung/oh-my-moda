**Task ID:** SA-355
**PR:** #953 https://github.com/wusung/oh-my-moda/pull/953
**分支：** SA-355-swe-20262580
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580
**Head：** b024f4514464fb7b2e264a73dce235f9a4bafc7e
**標題：** SA-355: 核准選單的「不再詢問」與切換 accept edits（B2a）
**開立：** task_pr.py 2026-12-29 09:20:44（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** SA-355（B2a）
**分支：** SA-355-swe-20262580
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-355-swe-20262580
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-355-swe-20262580.md

## 內容
REQ-316 B2a：核准選單第 2 項（WebFetch、MCP 的「不再詢問」；write、edit 的 accept edits；工作目錄外讀取的目錄）。B2b（Bash、auto 模式）與 B3（修改規則、tab to amend）未做。

- 存檔：`.claude/settings.local.json`，寫入 git repo 根目錄（worktree 用主 checkout）；原子替換、不跟隨符號連結、原檔不是有效 JSON 或型別不符時不覆寫。
- 主 checkout 的 local 檔走候選清單，只合併 permissions 的 allow、ask、deny；沙箱鎖定、無效規則、fail-closed 與原有流程一致。
- 效果檢查：第 2 項只在加入規則後同一判定放行時提供；ask、deny、受保護路徑、fail-closed、沙箱鎖定、內容省略、子代理的詢問都不提供。
- 會話規則：每回合、slash 命令、子代理共用；每次 run 同步給 AgentTool。
- 全域忽略檔：新建設定檔且 git 未忽略時，把 `**/.claude/settings.local.json` 加入使用者的 `core.excludesFile`（`git config --global --includes` 讀取位置）。

## 行為變更
- `WebFetch(domain:…)` 規則開始生效（含 deny、ask）；`domain:*` 符合所有主機；路徑、連接埠、使用者資訊會讓規則無效。
- WebFetch 不再自動跟到其他主機：重新導向到不同主機時不連線，回傳目標網址由模型重新呼叫。
- 可能修改使用者的全域 git 忽略檔（見上）。

## 驗收
- 整合測試 `oh-my-moda-cli/tests/it/sa355_*`（22 項）：同會話跨回合、Yes 對照、存檔失敗、deny、ask、同批兩個 WebFetch／Write、子代理共用、草稿中 Shift+Tab、清空後 Shift+Tab 對照。
- 單元測試：`local_rules`、`permission_rules/web_fetch`、`loop_/offers`、`session_rules`、`approval_prompt/dialog`、`stdin_gate/menu`。
- 設定層整合：`oh-my-moda-config/tests/it/sa355_local_rules.rs`。
- 逐組 GitHub 測試（分支 `5e255f525`，合併前）：sa355_ 52422267733（22）、d180_ 52422505643（12）、d184_ 52422705318（31，1 ignored 為既有）、d218_ 52422939560（9）、agent `--lib permission` 52423175260（21）、config `--lib permission_rules` 52423382155（120）、cli `webfetch` 52423647563（5）。
- 合併 main 後（`b024f4514`）：sa355_ 52424070275（22）。

## 未涵蓋
- B2b（Bash 的不再詢問與 auto 模式）、B3。
- `allowManagedPermissionRulesOnly`（程式中未實作）。
- `notebook_edit`：本建置沒有對應的內建工具。

## 文件
`docs/usage.md`（v0.12.0 起，含全域忽略檔）、`docs/notes/swe/SA-355.md`。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
