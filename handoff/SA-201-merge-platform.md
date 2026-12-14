**Task ID:** SA-201
**PR:** #111 https://github.com/wusung/oh-my-moda/pull/111
**分支：** SA-201-swe-20261286
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286
**Head：** 20b61d438b5238c1cbe2fa15f7cf11f16895d3a2
**標題：** SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊）
**開立：** task_pr.py 2026-12-15 05:33:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-201 task PR：實作 paste collapsing（REQ-201；對標 Claude Code）

本分支在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286/oh-my-moda 依 REQ-201 實作 ommd 互動輸入的貼上折疊。ommd 此前零 paste 處理（多行貼上被 read_line 逐行當成多次提交），從零實作。

**Task ID:** SA-201
**分支:** SA-201-swe-20261286（base main）
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-201-swe-20261286/oh-my-moda
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-201-swe-20261286.md

`git log --oneline main..HEAD`:
20b61d43 SA-201: 合併 main 解合入衝突並補 2026-12-14 swe-20261324 筆記
1ae97a6d Merge branch 'main' into SA-201-swe-20261286
e8ab2730 SA-201: 修正 paste_session 移動後再使用導致 cargo build 失敗
0edb5101 SA-201: 修正 PR #97 退回項目並合併 main 解合入衝突
3c8a54ed SA-201: 補 pty 整合測試並重推 PR #97（AC-201-10）
5fc57537 Merge branch 'main' into SA-201-swe-20261286
e8214941 SA-201: 修正 paste 模組編譯錯誤與模組化 lint 違規
727b695a SA-201: 修正貼上輸入被拆分為多次提交
84f4e5de Merge branch 'main' into SA-201-swe-20261286
936a5a06 SA-201: 合併 main 解 PR #97 衝突（--paste-cache-dir 與 main 端 --max-turns 並存），重推同一張 PR
1cda0506 SA-201: 實作 paste collapsing（REQ-201，bracketed paste 偵測＋800 字元／3 行折疊＋paste cache＋零寬字元移除）

改動檔案與原因：
- oh-my-moda/crates/oh-my-moda-cli/src/paste.rs（新）：貼上偵測（bracketed paste DECSET 2004 優先）、>800 字元或 >3 行折疊為 `[Pasted text #N +M lines]`、內容定址快取（~/.moda/paste-cache/<sha256>，檔 0600／目錄 0700）、佔位符展開（快取遺失則移除佔位符並印一行通知）、提交時移除零寬字元（FR-201-01/03/05/06/07；OQ-1＝800 字元／3 行，OQ-2＝~/.moda/paste-cache）
- oh-my-moda/crates/oh-my-moda-cli/src/interactive.rs（改）：互動 REPL 啟用 `\x1b[?2004h` bracketed paste，離開迴圈恢復；無該終端模式則以同批 stdin ≥2 換行為貼上啟示法；一次貼上跨多次 read_line 仍合併為單一輸入單元，不拆分為多次 agent.run（FR-201-02/03/04；AC-201-03/05）；提交前展開佔位符並移除零寬字元（FR-201-04/07）
- oh-my-moda/crates/oh-my-moda-cli/src/args.rs（改）：新增 `--paste-cache-dir`（--help 揭露，預設 ~/.moda/paste-cache；OQ-2）；--print／非互動 stdin 不做折疊（OQ-4＝否）
- oh-my-moda/crates/oh-my-moda-cli/src/main.rs（改）：註冊 `mod paste`
- oh-my-moda/crates/oh-my-moda-cli/src/paste/tests.rs（新）：佔位符格式、折疊門檻（800 字元／3 行）、展開與快取遺失、零寬移除（NFR-201-03）
- oh-my-moda/crates/oh-my-moda-cli/tests/sa201_paste_collapse.rs（新）：pty 整合測試（bracketed paste 顯示佔位符且模型收到完整原文；非 bracketed paste 僅提交一次；快取遺失後回取提交）（AC-201-01/05/06）
- oh-my-moda/docs/notes/swe/SA-201.md（新）：SA-201 任務筆記

非目標（REQ-201 §非目標）：圖片貼上、vim 模式、貼上內容自動寫檔（OQ-5＝否）、貼上復原快捷鍵。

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

OQ 裁決：OQ-1 沿用 CC 800 字元／3 行；OQ-4 `--print`/非互動維持原樣；OQ-5 不做超大貼上自動寫檔；OQ-2（paste-cache 路徑）／OQ-3（無 bracketed paste 啟示法細節）由 Lead 裁決。

本機不編譯（build／test 由 GitHub Actions 判定；不跑 cargo test，不寫測試報告／QA，不合併，不移除 worktree）。
