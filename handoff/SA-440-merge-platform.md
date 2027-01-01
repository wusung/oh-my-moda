**Task ID:** SA-440
**PR:** #1230 https://github.com/wusung/oh-my-moda/pull/1230
**分支：** SA-440-swe-20263029
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-440-swe-20263029
**Head：** d0bf156ffc3b2c8532c6fccb499f888c0b091bf4
**標題：** SA-440: 詢問期間目標被換成連結時拒絕寫入
**開立：** task_pr.py 2027-01-02 06:18:36（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-440：詢問期間寫入目標被換成連結時拒絕（PR 1）

Task ID：SA-440
分支：SA-440-swe-20263029
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-440-swe-20263029（cwd oh-my-moda 子目錄）
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-440-swe-20263029.md
Head：34e776fbd6 （`git log --oneline main..HEAD` 僅本任務 commit）

## 改動檔與原因

新增：
- `docs/notes/swe/SA-440.md`：實作筆記與殘留限制（外層 worktree 根，不碰內層 /oh-my-moda/docs/notes/）。
- `oh-my-moda/crates/oh-my-moda-config/src/file_update/pinned.rs`：PinnedTable、PinEntry、Refusal、pinned_check（逐層 O_NOFOLLOW 開父目錄、末層 O_NOFOLLOW|O_NONBLOCK 不帶 O_TRUNC、新檔 O_EXCL、fstat 比對、nlink>1 非 pin 拒、FIFO/socket/block 拒、char 直接寫）、pinned_write（同一 fd 讀寫 primitive，供單元測試）。
- `oh-my-moda/crates/oh-my-moda-config/src/file_update/pinned/tests.rs`：6 個單元測試（regular file match pin、target changed to external symlink、parent dir changed to symlink、hard link replacement refused、hard link that was pin at judge time allowed、new file at symlink location、fifo refused）。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/sa440_target_swap.rs`：整合測試（前綴 sa440_），互動 PTY：模型要求寫入、出現詢問提示後換檔再核准（y），期望拒絕且外部不變、輸出不含外部內容。涵蓋 write/edit/NotebookEdit 換成外部連結、父目錄換成連結、新檔位置連結、換成外部 hard link、對照（詢問前即為 hard link→寫入、不換檔→寫入）。

修改：
- `oh-my-moda/crates/oh-my-moda-config/src/file_update.rs`：加 `pub mod pinned;`。
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`：AgenticLoop 新增 `pub(crate) pinned: PinnedTable` 欄位；with_system_prompt 初始化 `pinned: PinnedTable::new()`。
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_/tool_call.rs`：file_target 解析後以 `symlink_metadata(t.path())` 記 pin（同 literal 以第一次為準）。
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_/file_gate.rs`：check_before_run 對 write/edit/NotebookEdit 在 invoke 前做 pinned_check，失敗則 `Err("refusing to write ...: {refusal}")`。
- `oh-my-moda/crates/oh-my-moda-cli/tests/it/main.rs`：依字母序加 `mod sa440_target_swap;`（sa437 之後、sa441 之前）。

## 驗收條件（REQ-250 5.3.1 / FR-250-03-10～12 / AC-250-03-10～13）
- write/edit/NotebookEdit 在核准後、寫入前重新解析並比對 pin；目標被換成連結（含 hard link）或父目錄變成連結 → 拒絕（一般工具錯誤）。
- NotebookEdit 比照 Write；hard link 拒；replace_all 套用到新內容時結果附 note。
- 詢問時無法解析則寫入拒絕；不涵蓋計畫檔、memory、Bash、MCP；D-375 原地寫入不可當防線（它跟隨連結）。
- quick_test.py test oh-my-moda-cli sa440_：QUICK PASS 且項數 > 0。
- oh-my-moda-config --lib pinned 單元測試：QUICK PASS 且項數 > 0。

## 殘留限制
- 開檔後父目錄被搬走會跟著寫；換成另一真實目錄照寫；外部行程原地改內容 PR1 擋不完（留待 PR2 做內容比對）。
- 不涵蓋計畫檔（寫在詢問前）、memory、Bash、MCP。

純功能實作，無大量刪除、無純文件任務標記。
