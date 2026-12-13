**Task ID:** SA-201
**PR:** #97 https://github.com/wusung/oh-my-moda/pull/97
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Head：** 1cda05065423eb3e3e79544f07362ff159a74861
**標題：** SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊）
**開立：** task_pr.py 2026-12-13 12:21:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-201
**Branch:** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286/oh-my-moda
**Dispatch:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261286.md
**Commits (main..HEAD):**
1cda0506 SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊＋paste cache＋零寬字元移除）

**改動檔案與原因：**
- crates/oh-my-moda-cli/src/paste.rs（新）：paste collapsing 核心邏輯（bracketed paste DECSET 2004 偵測；無該模式則單次 stdin 塊啟發式；>800 字元或 >3 行折疊為 [Pasted text #N +M lines]；內容定址 paste cache ~/.moda/paste-cache/<sha256>，檔 0600/目錄 0700，REQ-176 retention 整合點；佔位符還原，快取遺失時移除並通知；提交前移除零寬字元）。
- crates/oh-my-moda-cli/src/interactive.rs：互動輸入迴圈整合，啟用 bracketed paste（ESC[?2004h/l），跨 read_line 緩衝貼上內容，提交前 expand_placeholders + strip_zero_width，佔位符為一般可編輯文字可與一般文字混排。
- crates/oh-my-moda-cli/src/main.rs：註冊 mod paste（入口只做分派）。
- crates/oh-my-moda-cli/src/args.rs：新增 --paste-cache-dir 旗標（--help 揭露，OQ-2）。

**驗收條件（REQ-201）：**
- AC-201-01：bracketed paste 10 行 → [Pasted text #1 +10 lines]，模型收到完整 10 行原文且不含 [Pasted text。
- AC-201-02：1 行 100 字元不折疊，原樣進入輸入框。
- AC-201-03：佔位符後加文字並提交 → 模型收到「完整貼上內容＋該文字」。
- AC-201-04：刪除佔位符 → 整段消失，提交不含該段。
- AC-201-05：無 bracketed paste 貼上 5 僅提交一次，含全部 5 行。
- AC-201-06：快取遺失 → 一般 prompt 移除佔位符並通知；/ 命令取消提交且輸入框保留原文。
- AC-201-07：零寬字元 U+200B → 提交內容不含。
- AC-201-08：paste cache 檔 0600；transcript 僅佔位符與參照，不出現貼上全文。
- AC-201-09：--print 與非 TTY 路徑行為與現版一致（REQ-012 不受影響）。
- AC-201-10：cargo test --workspace 全綠（由 GitHub Actions 判定；本機不執行）。

**非目標（REQ-201 §非目標）：** 圖片貼上、Ctrl+Y/vim p 復原、語法高亮、超大貼上自動寫檔、vim 模式。

**約定：** 本機不編譯、不跑 cargo test、不寫測試報告／QA、不合併、不移除 worktree；build/test 由 GitHub Actions 判定。推分支、開 task PR、寫 PR 紀錄均經 task_pr.py 完成，未直接執行 gh。
