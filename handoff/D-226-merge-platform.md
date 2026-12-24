**Task ID:** D-226
**PR:** #740 https://github.com/wusung/oh-my-moda/pull/740
**分支：** D-226-swe-20262345
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-226-swe-20262345
**Head：** e6256226e53860e2e6b24baee37576147c8e63a5
**標題：** D-226: 沙箱命令換掉符號連結不影響設定與可寫範圍（含 D-227）
**開立：** task_pr.py 2026-12-24 08:35:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
沙箱命令換掉符號連結後，同時或之後啟動的 ommd 不再載入換上的設定，也不會把新目標當成可寫（D-226、D-227）。

**本次修正（審查退回 `46e9d6cc2`）**
- **受保護位置的存在判斷改以登記為準。** 另一個命令移除連結期間，後來的命令仍會保護並登記 `.git/hooks`、`.git/config`、`.claude/skills`、`commands`、`agents` 等位置。`.git` 讀不到時不再當成不存在。
- **命令執行前核對掛載（盤點同類時找到）。** 路徑檢查後、`bwrap` 掛載前，目錄若被換成相對連結，外部目標會變成可寫。現在 `bwrap` 掛載後先停住（`--block-fd`），核對各目錄仍在原處才放行，不符就不執行命令。見新檔 `tool/sandbox/mount_check.rs`。
- 已併入 #753：`settings.rs` 採 main 版本，兩處改動移到 `settings/claude_env.rs`、`settings/inspect.rs`。

**整體做法**
- 命令啟動前，把可寫目錄內相關連結的預期目標登記到 `~/.local/state/ommd/sandbox/links.json`。ommd 讀設定與解析可寫範圍時，以登記的目標為準。登記目錄在沙箱內整個遮住；登記檔損毀時不執行命令。
- 命令結束後還原連結，換上的內容移到同目錄的 `replaced/`。ommd 被 `kill -9` 時，由下一個 ommd 還原。
- 附加目錄在啟動時解析一次，沙箱與權限判斷共用，沙箱關閉時也適用。
- **行為改變（前一輪）：** `allowWrite` 列出讀不到的路徑時，所有沙箱命令都會拒絕執行。縮小這個範圍屬 D-237，不在本 PR。

**測試（真實沙箱；CI 可能沒有 `bwrap` 或 `socat`，綠燈不代表驗過隔離）**
- `OMMD_TEST_REQUIRE_BWRAP=1`：`d226_sandbox_links` 21 項、`sa093_sandbox_fs` 23 項通過。
- 新增 5 項端到端測試，其中 4 項在 `46e9d6cc2` 上失敗；佔位檔那項修正前就通過，作回歸用。掛載前換掉目錄的時間點，以 PATH 中的 `bwrap` 包裝程式製造。
- 找不到 `bwrap` 時，需要沙箱的 20 項印出 `SKIPPED`，其餘 1 項通過。
- 完整測試：3954 項通過、9 項失敗。失敗的都要測 Ctrl-C 或 SIGINT，原因是我以 `&` 在背景執行，SIGINT 被忽略；前景重跑所屬的兩支測試（27、17 項）全過。
- `cargo check --workspace --tests`、`module_lint.py` 通過。
- **NFR-073-01 尚未確認：** 這次多了一次掛載核對，請 qa 於 rc.1 重量。目前只有 debug 建置、負載 28～33 的參考值，中位數額外 23.6～60.5 ms。

**已知限制**
- 命令執行期間，ommd 以外的程式仍可能看到被換掉的連結；ommd 寫入設定檔時也仍走現在的連結。
- `bypassPermissions` 下，Write 仍會跟到附加目錄的新目標；此模式直接寫該目標本來就放行。
- 沙箱關閉時，換掉連結對下一個會話的影響不在範圍內。

分支 `D-226-swe-20262345`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-226-swe-20262345`。驗收條件：AC-073-41～44、NFR-073-01，以及交接單「修正輪 2」A 節。

```
e6256226e D-226: 受保護位置的存在判斷以登記為準；命令執行前核對掛載
a9d8cad95 Merge branch 'main' into D-226-swe-20262345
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
