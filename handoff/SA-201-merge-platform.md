**Task ID:** SA-201
**PR:** #111 https://github.com/wusung/oh-my-moda/pull/111
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Head：** 96de112dd7e627ea32294408010187dd466b7992
**標題：** SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊）
**開立：** task_pr.py 2026-12-15 06:28:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-201 task PR：修正 CI 建構失敗（paste collapsing REQ-201）

**Task ID:** SA-201
**分支:** SA-201-swe-20261286（base main）
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261286.md

本次修正與原因：
- 修正 `oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs` `handle_model_command`：`current_model = requested.to_string()` 對 `&mut String` 參數賦值觸發 E0382，`cargo build --workspace` 失敗（CI cargo build 失敗的直接原因）；改為 `*current_model = requested.to_string()`。
- 修正 SA-201 貼上啟示法回歸：`drain_available_stdin` 會把 TTY ECHO 回聲與首個 prompt 前預先輸入的多行併入同一貼上單元，致 `/exit` 不再匹配、互動迴圈不退出（d018/d023/sa154 失敗）；改為首個 prompt 前探 stdin（poll，20ms），已有資料視為預先輸入逐行提交，否則 read_line 阻塞後到達的資料才續讀併為單一貼上單元（AC-201-05），並把 TTY 回聲的重複首行合併為一行（collapse_echo_duplicate）。
- 修正 `oh-my-moda/crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs`：`Drop` 內 `libc::kill/close` 需 unsafe 塊（E0133）；`#[test]` 前的 `//!` 內建文註改為 `///`/`//`（E0753）；slash 命令路徑測試以 `wait_for` 抓快取遺失通知，不再僅 sleep。

`git log --oneline main..HEAD`：
96de112d SA-201: 修正 CI 建構失敗（paste collapsing REQ-201）
20b61d43 SA-201: 合併 main 解合入衝突並補 2026-12-14 swe-20261324 筆記

驗收條件（REQ-201 AC-201-01～09）：
- AC-201-01：pty 驅動 bracketed paste 餵入 10 行 → 輸入框顯示 `[Pasted text #1 +10 lines]`，模型收到的 prompt 含完整 10 行原文且不含 `[Pasted text`
- AC-201-02：貼上 1 行 100 字元 → 不折疊，原樣進入輸入框
- AC-201-03：貼上後於佔位符後輸入其他文字並提交 → 模型收到「完整貼上內容＋該文字」
- AC-201-04：刪除佔位符 → 佔位符整段消失，提交內容不含該段
- AC-201-05：無 bracketed paste 終端貼上 5 行 → 僅提交一次，內含全部 5 行
- AC-201-06：手動刪除 paste-cache 對應檔案後回取該歷史提交 → 一般 prompt 移除佔位符並通知
- AC-201-07：貼上含 U+200B → 提交內容不含 U+200B
- AC-201-08：paste cache 檔案權限 0600；session transcript 不出現貼上全文（僅佔位符）
- AC-201-09：`--print` 與非 TTY 路徑行為與現版一致

本機已以 `cargo check --workspace --tests`（exit 0）與 `cargo test --workspace --no-fail-fast` 驗證全綠；CI 為最終判定。
