**Task ID:** D-309
**PR:** #930 https://github.com/wusung/oh-my-moda/pull/930
**分支：** D-309-swe-20262553
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-309-swe-20262553
**Head：** 7f38dd73dd349d3b811568f9af367ce14dd1230f
**標題：** D-309: auto-mode reset 保留權限與符號連結，修 YAML don't 註解漏判（Redo）
**開立：** task_pr.py 2026-12-28 18:48:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-309（swe-ommd，Redo 補修 3 項）

Branch: D-309-swe-20262553
Commit: 7f38dd73d

補修項目（reset.rs / docs/usage.md）：
1. write_settings_file：暫存檔建立時即以 OpenOptions::mode(mode) 鎖定與原檔相同權限，消除先建檔再 chmod 的權限變寬空窗（0600/0640 settings.json 不再變 0664）。
2. yaml_has_comment：單引號只在純量起始位置開啟單引號模式；`don't` 內的撇號不再視為分隔符，避免 `don't # 註解` 漏判而誤寫檔案。
3. docs/usage.md 第 1863 行：auto-mode reset 只動使用者層設定檔（~/.ommd/settings.* 優先、~/.claude/settings.* 後援）；--settings 僅指向使用者層檔案時作為重置目標，managed 與專案層不動，不再暗示會改 OMMD_SETTINGS_FILE 指定的任意檔。

測試：
- cargo test -p oh-my-moda-cli --test it d192_auto_mode_reset：14 passed, 0 failed（含新增 T3b don't 撇號不遮蔽 # 註解）
- cargo test -p oh-my-moda-cli --lib：219 passed, 0 failed, 3 ignored
- cargo check --workspace --tests：通過，0 error
- scripts/py/module_lint.py：MODULE-LINT OK 1112，基準未調高

文件：docs/notes/swe/D-309.md 更新測試結果與 Redo 補修說明。
TASKPR OPEN

**已合入：** PR #930 e37851c443921bbd424009fcae87f59de12bd4b2（pr_merge.py）
