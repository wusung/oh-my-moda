**Task ID:** SA-098
**PR:** #360 https://github.com/wusung/oh-my-moda/pull/360
**分支：** SA-098-swe-20261780
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261780
**Head：** 92ae5f99ee1d20538a901d180af43347a15d1675
**標題：** SA-098 Keybindings (REQ-078)
**開立：** task_pr.py 2026-12-19 06:59:54（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-098
分支：SA-098-swe-20261780
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-098-swe-20261780/oh-my-moda
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-098-swe-20261780.md
需求：REQ-078-keybindings.md，驗收條件 AC-078-01～AC-078-07（keybindings 功能：按鍵綁定定義、解析、預設表、熱載入、/keybindings 子命令與互動模式指令）

背景：backlog 巡檢取最高優先且需寫 code 的 Pending 項目 SA-098 Keybindings，Medium 優先級，Status=Pending。舊分支 SA-098-swe-20261608 與 main 反覆衝突 7 輪，PR #277 已以 pr_close.py 關閉，lead 裁決從最新 main 重開分支重派。

本次修正（head 92ae5f99e）：從最新 main 重開分支；補齊 Keybindings（REQ-078）：action 目錄、預設合併與 null 解除、chord 解析器、熱載入、/keybindings。全部新功能各一個檔（settings/keybindings/{actions,defaults,file,keys,reload,resolver}.rs），測試放子模組檔；註冊 /keybindings 斜線命令與 help 行。

與前一輪行為不同的三處（依官方文件改，PR 說明附出處）：
- meta 改回對應 Alt。前一輪依 reviewer 意見改成 cmd，但官方文件寫 meta 是 Alt。審查可能對這點有意見。
- ctrl+ k 改為略過並警告。官方是讀成永遠不會觸發的連續按鍵，前一輪則當成 ctrl+k 生效。
- null 現在真的會解除預設綁定。前一輪只記警告，沒有存下來；改存 unbound 集合。

未做項目（PR 說明有逐條原因）：
- 實機按鍵觸發（AC-078-01／02／03／07）：ommd 互動模式是逐行讀輸入，沒有逐鍵處理的地方可以接解析器。這幾條目前只以單元測試驗證，要接上需另開 TUI 輸入需求。
- --debug 啟動時印警告：ommd 沒有 --debug 旗標。現在用 /keybindings 或 ommd keybindings 查看警告，符合 AC-078-04 的「啟動或 /keybindings」二擇一。
- 與 vim 模式共同測試：要等上面的按鍵層接上之後才能做。

驗證：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 全數通過（單一編譯工作、兩個測試執行緒重跑；第一次因系統記憶體不足被中止，非測試失敗）。

git log --oneline main..HEAD：
92ae5f99e SA-098: 補齊 Keybindings（REQ-078）：action 目錄、預設合併與 null 解除、chord 解析器、熱載入、/keybindings

**已合入：** PR #360 8eead3b2be0d5cd27a7ea65d9c9a0aaeae08487d（pr_merge.py）
