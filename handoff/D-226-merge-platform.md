**Task ID:** D-226
**PR:** #740 https://github.com/wusung/oh-my-moda/pull/740
**分支：** D-226-swe-20262345
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-226-swe-20262345
**Head：** 46e9d6cc264241997073d1bc8dad36710ba28994
**標題：** D-226: 沙箱命令換掉符號連結不影響設定與可寫範圍（含 D-227）
**開立：** task_pr.py 2026-12-24 01:22:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
沙箱命令換掉符號連結後，同時或之後啟動的 ommd 不再載入換上的設定，也不會把新目標當成可寫（D-226、D-227）。

**本次修正（審查退回 `e82cc0987`）**
- 可寫範圍的路徑無法解析（沒有權限、連結迴圈，或正被另一個命令換成連結）時，拒絕執行命令並說明路徑與原因。以前會略過該路徑，照常執行。
- 還原時讀不到連結或上層目錄，不再當成「沒有連結」：登記保留，權限恢復後由下一個命令或會話還原。
- 另修正兩個同類的繞過：
  - 命令以 `chmod 000 ~/.local` 讓其他會話讀不到登記。
  - 另一個命令刪除目錄，使本命令的固定掛載失效。
- **行為改變：** `allowWrite` 列出讀不到的路徑時，所有沙箱命令都會拒絕執行，直到修正設定或權限。

**做法**
- 命令啟動前，把可寫目錄內相關連結的預期目標登記到 `~/.local/state/ommd/sandbox/links.json`。ommd 讀設定與解析可寫範圍時，以登記的目標為準。登記目錄在沙箱內整個遮住；登記檔損毀時不執行命令。
- 命令結束後還原連結，換上的內容移到同目錄的 `replaced/`。ommd 被 `kill -9` 時，由下一個 ommd 還原。
- 附加目錄在啟動時解析一次，沙箱與權限判斷共用，沙箱關閉時也適用。

**真實沙箱測試（合入條件；CI 可能沒有 `socat`，綠燈不代表驗過隔離）**

commit `46e9d6cc2`：
`OMMD_TEST_REQUIRE_BWRAP=1 cargo test -p oh-my-moda-cli --test d226_sandbox_links --test sa093_sandbox_fs`
```
d226_sandbox_links  test result: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.56s
sa093_sandbox_fs    test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.30s
```
- 本次新增的 4 項端到端測試，修正前都失敗。例外：刪除目錄的案例改寫後，沒有在修正前的程式上單獨跑過。
- 全部 254 個測試執行檔（commit 前，程式內容相同）：3871 項通過、0 失敗；doctest、`cargo check --workspace --tests`、`module_lint.py` 通過。
- **額外時間 20 ms 內，本次無法確認：** 量測時負載 20～31（12 核心），修正後的中位數 17.2～58.6 ms。與修正前的版本交錯比較，看不出變慢。前一輪在負載 17.5～20.3 時為 6.4～10.8 ms。需在機器較閒時重量。

**已知限制**
- 命令執行期間，ommd 以外的程式仍可能看到被換掉的連結；ommd 寫入設定檔時也仍走現在的連結。
- `bypassPermissions` 下，Write 仍會跟到附加目錄的新目標；此模式直接寫該目標本來就放行。
- 沙箱關閉時，換掉連結對下一個會話的影響不在範圍內。

分支 `D-226-swe-20262345`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-226-swe-20262345`。驗收條件：AC-073-41～44、NFR-073-01，以及交接單「修正輪 1」。

```
46e9d6cc2 D-226: 無法解析或讀取的路徑不再當成沒有連結；登記保留並可自行還原
5cddb9e58 Merge branch 'main' into D-226-swe-20262345
e82cc0987 D-226: 筆記補第 12 項測試
1d6c4edde Merge branch 'main' into D-226-swe-20262345
308291861 D-226: 其餘設定讀取點改用登記的連結目標，補 hooks 與 disableAllHooks 的替換測試
a27796c16 Merge branch 'main' into D-226-swe-20262345
014f9b6c6 Merge branch 'main' into D-226-swe-20262345
8ddb8eacf D-226: 沙箱命令換掉符號連結不影響設定與可寫範圍（含 D-227）
```

🤖 Generated with [Claude Code](https://claude.com/claude-code)
