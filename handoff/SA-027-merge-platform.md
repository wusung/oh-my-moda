**Task ID:** SA-027
**PR:** #996 https://github.com/wusung/oh-my-moda/pull/996
**分支：** SA-027-swe-20262643
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-027-swe-20262643
**Head：** fda52999259a3dd4b7d360047e874458656c7c7e
**標題：** --disable-slash-commands 停用技能與命令，會話照常啟動
**開立：** task_pr.py 2026-12-30 02:00:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 摘要（SA-027，REQ-027）

`--disable-slash-commands` 改為與 Claude Code 相同：會話照常啟動，只停用技能與命令。之前互動模式會以結束碼 2 結束。

- 互動模式：任何 `/<名稱>` 都顯示 `Unknown command: /<名稱>`，不執行也不送給模型，包含 `/exit`。`exit`、`quit` 與 Ctrl-D 照常可用。以路徑開頭的輸入照常送給模型。
- `-p`：內建命令不執行，輸出 `/<名稱> isn't available in this environment.`，結束碼 0，不送請求。其他以 `/` 開頭的文字原樣送給模型。
- 模型拿不到 `Skill` 工具與技能清單（沿用既有做法）。
- 加上旗標時，`/usage` 等本機指令不再略過專案端點與代理設定的檢查。
- 不加旗標時行為不變。
- 使用說明更新在 `docs/usage.md`。

## 不在本 PR

- `No commands match` 提示：ommd 還沒有命令選單，併入 REQ-126。
- `-p` 的 `init` 沒有 `slash_commands`、`skills` 欄位，併入 REQ-031。

## 測試（GitHub Actions，commit `fda529992`）

cli 的 `sa027_`、`d114_dialog`、`d320_`、`d138_`、`d103_`、`d113_`、`d245_`、`sa095_` 全部通過。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #996 fb8519dcbddb2568a4678888c94384913f1d8712（pr_merge.py）
