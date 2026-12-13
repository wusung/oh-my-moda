**Task ID:** SA-201
**PR:** #97 https://github.com/wusung/oh-my-moda/pull/97
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Head：** 936a5a068693f5dcfbb6474fd3a58792a79071bb
**標題：** 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊＋paste cache＋零寬字元移除）
**開立：** task_pr.py 2026-12-13 13:26:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-201
**Branch:** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Dispatch:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261286.md

本次修正：PR #97 因本分支與 main 衝突無法合併（merge-guard／CI／review 退回，分類為實作缺陷）。在 worktree 內執行 `git merge main` 解衝突，僅 args.rs 發生衝突：本分支的 `--paste-cache-dir` 與 main 端新增的 `--max-turns` 同處插入，兩旗標並存保留；paste.rs（新）、interactive.rs、main.rs（mod paste，入口只做分派）與 main 端自動合併，未改行為。commit 936a5a06 為 merge commit，二親為 main 39bcb209。未在本機編譯／跑 cargo test（cargo 閘門擋，由 GitHub Actions 判定）。

Commits (main..HEAD):
936a5a06 SA-201: 合併 main 解 PR #97 衝突（--paste-cache-dir 與 main 端 --max-turns 並存），重推同一張 PR
1cda0506 SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊＋paste cache＋零寬字元移除）

改動檔案與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/paste.rs（新，來自 1cda0506）：paste collapsing 核心邏輯（bracketed paste DECSET 2004 偵測；>800 字元或 >3 行折疊為 [Pasted text #N +M lines]；paste cache；零寬字元移除）
- oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs：互動輸入迴圈整合 bracketed paste
- oh-my-moda/crates/oh-my-moda-cli/src/main.rs：註冊 mod paste（入口只做分派）
- oh-my-moda/crates/oh-my-moda-cli/src/args.rs：新增 --paste-cache-dir 旗標；與 main 端 --max-turns 並存（本次衝突解決）

驗收條件（REQ-201）：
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

非目標（REQ-201 §非目標）：圖片貼上、Ctrl+Y/vim p 復原、語法高亮、超大貼上自動寫檔、vim 模式。
