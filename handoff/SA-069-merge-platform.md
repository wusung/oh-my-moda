**Task ID:** SA-069
**PR:** #1213 https://github.com/wusung/oh-my-moda/pull/1213
**分支：** SA-069-swe-20262901
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901
**Head：** 9146c3191829a1bcd723b2323b775b305b209a00
**標題：** purge 查無資料時結束碼為 1
**開立：** task_pr.py 2027-01-01 18:26:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-069
Branch: SA-069-swe-20262901
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-069-swe-20262901

## 本次修正與原因（重推 PR #1213）

前一輪因 `handoff/SA-069-lead.md` 被帶入任務分支，觸發 merge-guard：「task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）」，PR #1213 未合併。

本次修正：
- 以 merge-base 內容還原 `handoff/SA-069-lead.md`（`git restore --source=<merge-base> -- handoff/SA-069-lead.md`），任務分支不再異動 handoff/；`git diff <merge-base> HEAD -- handoff/` 為空。
- 補寫 `docs/notes/swe/SA-069.md` `## 2027-01-01 swe-20262952` 筆記（結果／根因／教訓，見 worktree 根目錄外層 docs/）。
- 程式碼與測試異動未動：`oh-my-moda/crates/oh-my-moda-cli/src/commands/purge.rs` 等 SA-069 既定檔維持不變。

## git log --oneline main..HEAD

```
9146c31918 SA-069: 將 handoff/SA-069-lead.md 還原至 merge-base 版本（task PR 不得異動 handoff/）；補寫 swe 筆記
2daf271bc8 SA-069: 寫入 handoff Reply 完成回報
94de1cfdd4 SA-069: fix sa089 test --all third -y expectation
e3c9c7be47 SA-069: purge 查無資料時結束碼為 1，移除除錯輸出
ab34e02efc SA-069: use assert_eq! to show actual exit code in test failure
21c7ce9952 SA-069: use panic to show actual exit code in test failure
c5f566683a SA-069: include stdout/stderr in assert failure messages
47c9a47f3c SA-069: add debug output to failing purge no-data tests
5a92cf5b39 SA-069: 簡化 assert 訊息，僅印實際 exit code
28c0c7118c SA-069: 讓 assert_no_data 的 panic 訊息顯示實際 exit code
104bf84591 SA-069: 修正 sa069 測試兩處錯誤
4c568a70ff SA-069: 修正 sa069_purge_no_data.rs 與 sa344_support API 不符
69a3a2a378 SA-069: 修正 sa069_purge_no_data.rs 將 &String 傳入 &[&str] 參數的型別錯誤
b1f91dd643 SA-069: 修正 purge_cmd 將 home 移動後又借用的編譯錯誤
dd87101b7c SA-069: purge <path> 查無資料時以結束碼 1 結束
```

## 驗收條件（REQ-069）

- `ommd purge <path>` 查無 project data → 結束碼 1，stderr 印完整訊息，stdout 為空，檔案不變（AC-069-05、FR-069-06、AC-069-19）。
- `--all` 全無資料維持結束碼 0。
- 有執行中背景工作時維持現行行為（exit 0）。

## 驗證結果（GitHub quick_test，非本機 cargo）

- `quick_test test oh-my-moda-cli sa069_`: QUICK PASS，6 passed，0 failed
  https://github.com/wusung/oh-my-moda/actions/runs/53125234575
- `quick_test test oh-my-moda-cli purge`: QUICK PASS，65 passed，0 failed（更早 commit 已驗證）

## 未執行（由 lead／platform 後續處理）

- task PR 合併、worktree 移除（本腳本僅開/更新 PR，不合併、不直接執行 gh）。
