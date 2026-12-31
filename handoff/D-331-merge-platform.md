**Task ID:** D-331
**PR:** #1082 https://github.com/wusung/oh-my-moda/pull/1082
**分支：** D-331-swe-20262754
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-331-swe-20262754
**Head：** 2a3bb44154251ab33e995f1cb1a64e46134f5735
**標題：** 子代理可再委派自訂代理，巢狀層數可調整
**開立：** task_pr.py 2026-12-31 16:39:57（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-331
**分支:** D-331-swe-20262754

## 問題

子代理看不到自訂代理：它拿到的是另一份只有內建代理的清單，因此無法再委派 `.claude/agents/*.md` 或 `--agents` 定義的代理。巢狀層數固定為 2，與 Claude Code 不同，也不能調整。

## 改動

- 子代理與主會話共用同一份代理清單，可以再委派自訂代理。
- 代理的 `tools: Agent(名稱)` 清單在子代理中視為 `Agent`；`disallowedTools` 照常生效。
- 巢狀層數預設改為 3，可用環境變數 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` 調整。空字串、`0`、負數、非數字都用預設值。
- 到達上限的子代理拿不到 `Agent` 工具。
- 子代理在父代理的執行緒堆疊上執行。層數可以調高後，每次執行前以 `stacker` 確認剩餘堆疊，不足時擴充，避免行程中止。

## 新增相依套件

`stacker` 0.1。不改用 `tokio::spawn`，因為層數、worktree 狀態與重試標記存在 task-local，換 task 會遺失。

## 測試

Commit `2a3bb4415`：

- oh-my-moda-agent `d293_`：2 項通過（run 52931201937）
- oh-my-moda-agent `d292_`：2 項通過（run 52931457887）
- oh-my-moda-agent `subagent`：52 項通過（run 52931687821）
- oh-my-moda-agent `--lib`：1641 項通過（run 52931976366）
- oh-my-moda-cli `d331_`：8 項通過（run 52932285155）
- oh-my-moda-cli `sa381_`：28 項通過（run 52932543442）
- oh-my-moda-cli `d166_`：7 項通過（run 52932800211）

`d293_` 含一項把上限設為 12、實際遞迴 12 層的測試。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #1082 1661c653b1ae721370923cb9e9c4c87beaf1a5a8（pr_merge.py）
