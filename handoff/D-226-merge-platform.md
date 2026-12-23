**Task ID:** D-226
**PR:** #740 https://github.com/wusung/oh-my-moda/pull/740
**分支：** D-226-swe-20262345
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-226-swe-20262345
**Head：** e82cc0987712d5900e3ebf1762013651990f6607
**標題：** D-226: 沙箱命令換掉符號連結不影響設定與可寫範圍（含 D-227）
**開立：** task_pr.py 2026-12-24 00:05:09（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
沙箱命令換掉符號連結後，同時或之後啟動的 ommd 不再載入換上的設定，也不會把新目標當成可寫（D-226、D-227）。

**做法**
- 命令啟動前，把可寫目錄內相關連結的預期目標登記到 `~/.local/state/ommd/sandbox/links.json`。ommd 讀設定與解析可寫範圍時，以登記的目標為準。登記目錄在沙箱內整個遮住；登記檔損毀時不執行命令。
- 命令結束後還原連結，換上的內容移到同目錄的 `replaced/`。ommd 被 `kill -9` 時，由下一個 ommd 還原。
- 附加目錄在啟動時解析一次，沙箱與權限判斷共用，沙箱關閉時也適用。

**真實沙箱測試（合入條件；CI 可能沒有 `socat`，綠燈不代表驗過隔離）**

commit `e82cc0987`：
`OMMD_TEST_REQUIRE_BWRAP=1 cargo test -p oh-my-moda-cli --test d226_sandbox_links --test sa093_sandbox_fs`
```
d226_sandbox_links  test result: ok. 12 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.39s
sa093_sandbox_fs    test result: ok. 23 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.54s
```
- 修正前：d226 原有的 11 項有 10 項失敗，唯一通過的是對照組。第 12 項是之後補的，沒有在修正前的程式跑過。
- 全部 248 個測試執行檔（`1d6c4edde`，與最後的 commit 只差筆記）：3795 項通過，0 失敗；doctest、`cargo check --workspace --tests`、`module_lint.py` 通過。
- 較早的高負載執行中，四項與本改動看似無關的測試曾偶發失敗，原因未查明；清單在交接單 Reply。
- ommd 額外時間中位數 6.4～10.8 ms（上限 20 ms，負載 17.5～20.3）。

**已知限制**
- 命令執行期間，ommd 以外的程式仍可能看到被換掉的連結；ommd 寫入設定檔時也仍走現在的連結。
- `bypassPermissions` 下，Write 仍會跟到附加目錄的新目標；此模式直接寫該目標本來就放行。
- 沙箱關閉時，換掉連結對下一個會話的影響不在範圍內。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
