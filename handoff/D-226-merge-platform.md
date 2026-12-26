**Task ID:** D-226
**PR:** #740 https://github.com/wusung/oh-my-moda/pull/740
**分支：** D-226-swe-20262345
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-226-swe-20262345
**Head：** 08edb32c261e170ebd75e7a52cc188a9e5f8e591
**標題：** D-226: 沙箱命令換掉符號連結不影響設定與可寫範圍（含 D-227）
**開立：** task_pr.py 2026-12-24 10:39:16（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
沙箱命令換掉符號連結後，同時或之後啟動的 ommd 不再載入換上的設定，也不會把新目標當成可寫（D-226、D-227）。

**本次修正（審查退回 `e6256226e`）**
- **每一個掛載都在命令執行前核對，不限於本命令可寫範圍內的。** 另一個會話的可寫範圍可能涵蓋本會話的工作目錄、`allowWrite` 或附加目錄，在檢查之後、`bwrap` 掛載之前換掉它們。不符就不執行命令。
- **同類缺口一併修正：** `denyRead` 的遮蓋落到別處時，原本的內容可讀；唯讀掛載與佔位檔落到別處時，命令可在原處換上自己的內容。
- 佔位檔改經由已開啟的上層目錄建立與刪除。這是 ommd 自己的寫入，不在沙箱內，原本會跟隨換上的連結。
- 主要程式在 `tool/sandbox/mount_check.rs` 與 `mounts.rs`；逐項判斷表在交接單 `D-226-swe-20262373.md` 的 Reply。

**整體做法**
- 命令啟動前，把可寫目錄內相關連結的預期目標登記到 `~/.local/state/ommd/sandbox/links.json`。ommd 讀設定與解析可寫範圍時，以登記的目標為準。登記目錄在沙箱內整個遮住；登記檔損毀時不執行命令。
- 命令結束後還原連結，換上的內容移到同目錄的 `replaced/`。ommd 被 `kill -9` 時，由下一個 ommd 還原。
- 附加目錄在啟動時解析一次，沙箱與權限判斷共用，沙箱關閉時也適用。
- **行為改變（前幾輪）：** `allowWrite` 列出讀不到的路徑時，所有沙箱命令都會拒絕執行。縮小這個範圍屬 D-237，不在本 PR。

**測試（真實沙箱；CI 可能沒有 `bwrap` 或 `socat`，綠燈不代表驗過隔離）**
- 新檔 `d226_mount_race`：掛載前換掉路徑共 16 例，修正前全部失敗，修正後全過；另有一般檔案、`/dev/shm`、`/`、含空白路徑等不誤擋的案例。
- 真實搶時間：修正前 840 次外洩 6 次，修正後 1800 次 0 次。CI 只跑 10 次，偵測力很低，回歸主要靠上面 16 例。
- `OMMD_TEST_REQUIRE_BWRAP=1`：`d226_sandbox_links` 21 項、`sa093_sandbox_fs` 23 項通過。
- 完整測試（前景）：CLI 2014 項、其他 crate 1972 項通過，0 失敗。之後只改了搶時間測試的寫法與文件，該測試檔另外重跑 3 次全過。
- `cargo check --workspace --tests`、`module_lint.py` 通過。
- **NFR-073-01 尚未確認：** 每個命令都多了核對，請 qa 於 rc.1 重量。目前只有 debug 建置、負載約 83 的參考值，額外 83～94 ms，其中核對本身中位數 6.3 ms。

**已知限制**
- 檢查之前就已換掉的路徑，ommd 無從得知原本的內容；檢查時不存在、之後才出現的 `denyRead` 路徑不會被遮住。
- 命令執行期間，ommd 以外的程式仍可能看到被換掉的連結；ommd 寫入設定檔時也仍走現在的連結。
- `bypassPermissions` 下，Write 仍會跟到附加目錄的新目標；此模式直接寫該目標本來就放行。
- 沙箱關閉時，換掉連結對下一個會話的影響不在範圍內。D-254（殘留空的 `.claude` 目錄）另行派工。

分支 `D-226-swe-20262345`；worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-226-swe-20262345`。驗收條件：AC-073-41～44、NFR-073-01，以及交接單「修正輪 3」。

```
08edb32c2 D-226: 命令執行前核對每一個沙箱掛載，不限於本命令可寫範圍內的
1c58ab834 Merge branch 'main' into D-226-swe-20262345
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

**已合入：** PR #740 1a5eeb210a3d8114c01b806c452a07c8271e419f（pr_merge.py）
