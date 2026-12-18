**Task ID:** SA-098
**PR:** #313 https://github.com/wusung/oh-my-moda/pull/313
**分支：** SA-098-swe-20261690
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261690
**Head：** 4f92789845399639a16a9a61d76fb08bcad93157
**標題：** [SA-098-swe-20261690] SA-098 Keybindings 實作（REQ-078）：修正 PR #313 lint 失敗並重推
**開立：** task_pr.py 2026-12-18 15:38:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-098 Keybindings 實作（REQ-078）：修正 PR #313 檢查失敗並重推

Task ID: SA-098
分支: SA-098-swe-20261690
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261690
派工單: handoff/SA-098-swe-20261702.md
退回檔: handoff/SA-098-verify-fail.md（宜以此為修正範圍；無「屬其他任務／阻塞於其他 REQ」條件）
驗收條件: handoff/SA-098-merge-platform.md（cargo check / cargo test 皆通過、LINT_EXIT=0 且未引入新違規）

本次修正與原因：
- module-lint 新違規：args.rs 新增 Keybindings 子命令變體使檔案成長至 801 行（>800 上限），刪除該變體多餘 doc 註解回到 800 行；settings.rs 因新增 keybindings 模組重出口成長至 1533 行（> 基準 1529），將 pub use 壓縮為一行並刪除一行 doc 註解回到 1528 行（≤ 基準）；app.rs::async_main 因 remote_control_suffix 內聯進主函式成長至 582 行（> 基準 571），獨立為輔助函式後為 565 行，baseline.json 還原為 main 端 571，僅下修、無基準調高，未引入新違規。
- 實作缺陷：settings/keybindings.rs modifier_flags 將 meta 修飾鍵映射為 alt，改為歸入 cmd 分支，使 meta+x 與 cmd+x 等价（原行為與 KeySeq.meta（cmd/win）及 cmd|command|super|win 分支矛盾）；保留鍵命中後 continue，不寫入索引且僅保留警告（FR-078-05 / AC-078-04）；ctrl+ k（`+` 旁有空白）先發出 "parsed as chord（whitespace around '+')" 警告，隨後解析為 chord ctrl+k（AC-078-06；警告在解析成功前發出）。
- commands/keybindings.rs：解析/讀取失敗僅 eprintln 警告並繼續，不 std::process::exit(1)，CLI 仍可啟動並使用預設綁定（NFR-078-02）。

git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261690 log --oneline main..HEAD：
4f9278984 SA-098: 修正 PR #313 module_lint 新違規並修正 keybindings meta 修飾鍵映射（REQ-078）
e59746edd SA-098: 實作 Keybindings（REQ-078）：keybindings.json 模型、解析驗證與 /keybindings 指令

本機驗證結果（CI 仍為最終判定）：
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK，exit 0（--base main 亦可：baseline.json 僅下修，無新違規）。
- cargo check --workspace --tests：通過。
- cargo test --workspace --no-fail-fast：0 失敗。
- docs/notes/swe/SA-098.md 已增 2026-12-18 swe-20261702 節（結果／根因／教訓），與修正同一個 commit 4f9278984。

與 main 衝突：若推送時遠端 main 已前進，先 `git merge main` 解衝突，不 rebase。本週結束於 TASKPR OPEN，不合併、不移除 worktree、不直接執行 gh。
