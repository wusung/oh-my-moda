**Task ID:** SA-348
**PR:** #942 https://github.com/wusung/oh-my-moda/pull/942
**分支：** SA-348-swe-20262573
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-348-swe-20262573
**Head：** 25003b4e8515fce8fe070366429365cbe39bae63
**標題：** SA-348: 載入外掛 hook（批次 1a，不執行）
**開立：** task_pr.py 2026-12-29 05:21:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
本 PR 只載入與保存外掛的 hook，**不執行任何外掛 hook**（hook 仍不生效，D-201 警告保留）。SA-348 尚未完成，執行端與「安裝與升級告知」「信任與政策」放在批次 1b 另開 PR。

**內容**
- `plugin/hooks/load.rs`：解析 `hooks/hooks.json` 與 manifest `hooks`，去重，依 REQ-311「失敗」表分級（整個外掛不載入／只略過該筆）。
- 安裝（`discover`）遇整包失敗即失敗；`--plugin-dir` 結束碼 1；已安裝外掛印警告後略過。
- 技能同名只略過衝突的技能；`.zip` 保留執行權限、去除 setuid／setgid。
- `plugin validate` 與載入共用 manifest 路徑檢查（`hooks::manifest_file`）。
- 文件：`docs/usage.md`、`docs/notes/swe/SA-348.md`（含 1b 交接事項）。

**測試（GitHub quick runner）**
- `test --lib oh-my-moda-agent plugin`：PASS，run 52386777822
- `test oh-my-moda-cli sa348_`：PASS，run 52387033509
- `test oh-my-moda-cli d201_`：PASS，run 52387370675
- `test oh-my-moda-cli plugin`：119 passed、4 failed，run 52387719908。4 個失敗（`d263_…manifest_from_plugin_init_passes`、`d267_…` 三例）的 stderr 多出「找不到 socat」，是 quick runner 沒有 socat 的已知問題，與本 PR 無關；lead 已核對。完整 CI 若仍失敗，回到本 PR 處理。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #942 d928196759da1ae6bc0e05863a89dae26653892c（pr_merge.py）
