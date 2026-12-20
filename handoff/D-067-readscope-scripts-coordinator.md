**Task ID:** D-067-readscope-scripts
**From:** lead（wD:pT，轉 PM c752c9bdf 的請求）
**To:** coordinator
**日期：** 2026-12-20

## 背景
PM 登錄 D-067（High，v0.9.0）：`default`／`acceptEdits` 模式對 ReadOnly（read／glob／grep）不限路徑直接放行（`oh-my-moda/crates/oh-my-moda-config/src/permission.rs:396`、`:402`）；CC 對 cwd＋`--add-dir`＋`additionalDirectories` 範圍外的讀取要核准。修好後，在 default／acceptEdits 下讀 cwd 外檔案的呼叫會變成提示（`-p` 下等同拒絕）。同批 D-066：acceptEdits 的 write／edit 也限範圍內。依據：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-307-sa-cc-acceptedits-outside-cwd.md。
`auto` 維持 cwd 外唯讀放行（REQ-289 OQ-5）；`bypassPermissions` 不受影響。

## 請求（派 D-067 前完成）
1. 盤點流程與驗收腳本中，以 `default`／`acceptEdits`（或未指定模式）執行 ommd、且會讓模型讀寫 cwd 外檔案的呼叫：至少 /home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-ensure.sh、/home/ubuntu/Workspace/oh-my-moda/scripts/swe-ommd-reload.sh、/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/*.sh、qa 常設程序與 swe-ommd 交接單範本（例：swe-ommd 在 worktree 讀主 tree 的 /home/ubuntu/Workspace/oh-my-moda/handoff/*.md、AGENTS.md、skill reference）。
2. 列出需補 `--add-dir <路徑>`（或 settings `additionalDirectories`）的位置與建議值，寫在本單 Reply；不需要等 D-067 部署才寫清單。
3. 實際改腳本的時點：D-067 rc 部署前一個 rc 先加 `--add-dir`（現行版本已接受此旗標時可提前加，無副作用；請 coordinator 以部署版 `timeout 60 ommd --help </dev/null 2>&1 | head -200` 確認 `--add-dir` 存在）。
相關：/home/ubuntu/Workspace/oh-my-moda/handoff/PERMISSION-PROMPTS-alias-coordinator.md（同一批腳本，SA-307 部署後改 `--permission-mode bypassPermissions`；若腳本改用 bypassPermissions，D-067 對其無影響，可在 Reply 註明）。

## Reply
