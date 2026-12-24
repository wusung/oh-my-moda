**Task ID:** D-172
**PR:** #761 https://github.com/wusung/oh-my-moda/pull/761
**分支：** D-172-swe-20262374
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-172-swe-20262374
**Head：** f92f97b7663c2bb937359fb0c780d0541dcd47fd
**標題：** D-172: 唯讀的 Bash 命令免詢問
**開立：** task_pr.py 2026-12-24 13:02:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
`ls`、`cat a.txt`、`grep -rn x .`、`ls | wc -l` 這類只讀取工作目錄的 Bash 命令不再詢問，`-p` 也能執行（REQ-304 A 階段）。`git` 命令不在本次範圍（SA-333），仍會詢問。

Task ID：D-172；分支 `D-172-swe-20262374`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-172-swe-20262374`

**本次修正（審查三點與 CI）**
- CI 編譯失敗：main 的 #740 移除了 `follow_links`，改用 `resolve::walk`。
- `cp evil .venv/bin/ls && ls`：前面有靠規則放行的段落時，PATH 含工作目錄內的目錄就會詢問，即使目錄還不存在。
- `printf -v PATH . && ls`：原本列出會改變 shell 的命令，現在反過來，只有確定是外部程式的段落才讓後面的段落免規則（`permission_rules/bash/external.rs`）。
- `diff -r -x sub/* a`、`cd a && grep -r ../b/*`：未加引號的萬用字元只能是檔案引數，由 `readonly/options.rs` 統一檢查。
- 審查沒有提到的一項：`echo x > ./-r && grep x *` 會把剛寫出的檔名當成選項，現在也會詢問。

**行為**
- 判定採白名單：命令、選項、語法、路徑與命令的實際位置都確定唯讀才放行，其餘照原流程詢問。這項判定不是安全邊界。
- 順序：deny → ask → hook 的 ask → 唯讀放行 → 其他規則。`auto` 模式不送分類器；設定檔損毀時仍會詢問或拒絕。
- 設有 `Read(路徑)` 的 deny 或 ask 規則時，`grep -r`、`rg`、`cat *.txt` 等可能讀到規則涵蓋的檔案就會詢問（FR-304-19），刻意比 Claude Code 嚴格。
- `grep -rn --include=*.rs x .` 沒加引號時會詢問；`--include='*.rs'` 不會。

**測試**
- 合併 main 後：270 個測試檔共 4,145 項，4,135 通過、0 失敗、10 忽略。上一版說明的 3,788 項很可能漏跑了部分測試檔，這次逐檔核對過數目。
- 端到端測試以 dash 與 bash 作為 `sh`，確認工作目錄內假的 `ls` 沒有被執行。
- 隨機測試在 bwrap 沙箱內實際執行判定為唯讀的命令，新增「規則段落＋唯讀段落」與「各位置的萬用字元」。逐一放回舊寫法時，測試都會失敗。
- 隨機測試約需 457 CPU 秒，拆成 12 個平行測試；在滿載的機器上要 158～203 秒。

**驗收條件**：REQ-304 未標「B」的 AC，以及 `handoff/D-172-swe-20262374.md`「修正輪 1」各項；逐項結果在 `handoff/D-172-swe-20262379.md` 的 Reply。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
