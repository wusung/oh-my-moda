**Task ID:** SA-448
**PR:** #1202 https://github.com/wusung/oh-my-moda/pull/1202
**分支：** SA-448-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-448-swe-20262796
**Head：** c5bd4fd0dafbc2fcfbbfeb3a193c672f6e25fd2b
**標題：** -p 不存在的斜線命令附 system-reminder（修正 CI NEWFAIL 與 merge-guard FAIL）
**開立：** task_pr.py 2027-01-02 16:57:14（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-448 任務 PR 重推（修正 CI NEWFAIL 與 merge-guard FAIL）

## 修正內容
1. merge-guard FAIL（task PR 改了 handoff/）：已以 main 版本還原 handoff/，`git diff main -- handoff/` 為空；task PR 不再碰交接單。
2. 合併誤傷清理：前輪 `git merge main` 解衝突時保留 branch 版本，誤刪了 main 在分支點後新增或修改的檔（21 個 handoff 檔、d390/d396/sa145/sa418 測試、api_error/result_kind、subagent/output_scan、plugin/validate/catalog+output 原始碼等），以 `git checkout main -- <檔>` 逐檔還原；最終 `git diff main` 僅餘本任務的 8 個檔。
3. CI NEWFAIL sa344_purge_entries::concurrent_mcp_add_and_purge_lose_nothing：平行 mcp add/purge 時序測試，與 SA-448 斜線命令無關，base run 53265915155 已通過，重跑 53274678679 通過，視為 flaky，未改程式碼。

## 分支／worktree
- 分支：SA-448-swe-20262796
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-448-swe-20262796
- 派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-448-swe-20263107.md

## Commits (main..HEAD)
c5bd4fd0da SA-448: 還原 handoff/ 與 main 一致，移除合併誤傷，僅保留本任務 print_unknown 等改動
fa02528d5b Merge branch 'main' into SA-448-swe-20262796
b719be0d72 SA-448: merge main 解決 PR 與 main 衝突，handoff/ 與 main 保持一致
68ece0cd68 SA-448: 還原 handoff/ 與 main 保持一致（task PR 不碰交接單）
1e9507e6a1 SA-448: handoff/ 與 main 保持一致（task PR 不碰交接單）
a6a8fccbd2 SA-448: 合入 main 解決 PR 與主衝突（保留 sa448_unknown_slash_command 註冊）
34de47e6c0 SA-448: 補寫 2027-01-01 swe-20262944 修正筆記
f74f606461 SA-448: 修正 near_existing 比對去掉 registry::COMMANDS 前導 /
43d318cf70 SA-448: safe_mode 早期返回並清理註解
6122620243 SA-448: 修正 print_unknown 邊界判斷與 merge-guard handoff 違規
469ab0f133 SA-448: 縮小「與現有命令相近」的判斷範圍，僅檢查 registry::COMMANDS
1b64ab75c6 SA-448: 修正邊界，與現有命令相近的斜線命令不附提醒
931dcc5cd5 SA-448: 補寫交接單 Reply 與驗收結果（cargo check / module_lint / quick_test 均通過）
1b72071915 SA-448: -p 不存在的斜線命令附 system-reminder，原文照送且結束碼 0

## 驗收條件
- quick_test.py check oh-my-moda-cli：QUICK PASS local c5bd4fd0d
- quick_test.py test oh-my-moda-cli sa448_：9 passed；0 failed（GitHub run 53273437912）
- quick_test.py test oh-my-moda-cli sa318_：38 passed；0 failed（GitHub run 53273746675，SA-318 行為保持一致）
- quick_test.py test oh-my-moda-cli d138_：13 passed；0 failed（GitHub run 53274042712）
- quick_test.py test oh-my-moda-cli sa344_purge_entries：失敗後重跑通過（GitHub run 53274678679，flaky，非本任務程式碼）
- 工作目錄乾淨，位於分支 `SA-448-swe-20262796`
