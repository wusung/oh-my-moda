# FIX-CI-MAIN-001 Merge Platform

**Task ID:** FIX-CI-MAIN-001
**From:** coordinator
**Branch:** FIX-CI-MAIN-001-coord
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/FIX-CI-MAIN-001-coord
**Commit:** 5e505194（base main d79d0a06）

## 根因與修法
| 問題 | 根因 | 修法 |
|---|---|---|
| build-test 偶發：skills::tests::execute_failing_skill_reports_error_without_panicking「Text file busy (os error 26)」（CI run 48233287526） | 測試寫入 run.sh 後立即 exec；同一測試行程其他執行緒在寫入 fd 開啟期間 fork，子行程在自己 exec 前持有該 fd（O_CLOEXEC 才關），exec 新腳本得 ETXTBSY。Linux 多執行緒 fork+exec 已知競態，正式程式（使用者剛寫完 skill 腳本即執行）同樣可能遇到 | skills.rs 新增 `retry_on_etxtbsy`（raw_os_error 26 才重試，最多 5 次，退避 20/40/60/80 ms）；execute_skill 的直接 exec 與 `sh <script>` 退路都經它 spawn。新增 3 個單元測試（可注入 spawn 閉包：重試後成功、達上限放棄、非 ETXTBSY 不重試） |
| windows-build：daemonize 0.5.0 E0433 `unix` not in `os`・libc uid_t/gid_t | daemonize 只支援 unix，卻是無條件依賴 | Cargo.toml 移到 `[target.'cfg(unix)'.dependencies]`；main.rs `--background` 區塊 `#[cfg(unix)]`，非 unix 印「Error: background sessions (--background) are currently supported only on Linux/macOS」並 exit 1 |
| windows-build（daemonize 修掉後才浮現）：oh-my-moda-agent libc termios/tcgetattr/ECHO、winsize/ioctl/TIOCGWINSZ 不存在 | loop_.rs stdin_echo_suspended、tool_render.rs terminal_width 用 unix-only libc API | 以 `#[cfg(unix)]` 隔離；非 unix：echo 視為開啟（false）、寬度走 COLUMNS → 80 既有 fallback |

其他「寫腳本後立即執行」處檢查（rg 'Permissions::from_mode|set_permissions' crates）：
- agent/tests/skills_test.rs write_skill：經 Agent→execute_skill，已由同一 retry 櫻蓋。
- cli/tests/ide_flag.rs：腳本由 ommd 子行程（另一個行程）在啟動後才 exec，寫入 fd 早已關死了，fork 繼承窗口僅 μs 級，未改。
- agent/src/tool/exit_plan_mode.rs：只 chmod 0600 計畫檔，不執行，不相關。

## 驗收條件與實測（worktree 內）
- cargo check --workspace：Finished，0 error
- cargo test --workspace --no-fail-fast：exit 0；合計 passed=561 failed=0 ignored=10（55 個 test result 全 ok）
- `cargo test -p oh-my-moda-agent execute_failing_skill -- --test-threads=16` ×30：pass=30 fail=0
- 加壓：`cargo test -p oh-my-moda-agent --lib skills:: -- --test-threads=16`（11 測試，含 3 個寫腳本即執行者）×30：pass=30 fail=0
- `cargo check --workspace --target x86_64-pc-windows-gnu`：Finished，0 error（需 gcc-mingw-w64-x86-64 供 ring 建置）
- `cargo build --workspace --target x86_64-pc-windows-gnu`：Finished，產出 target/x86_64-pc-windows-gnu/debug/ommd.exe（CI windows-build 跑的就是 cargo build --workspace）
- `cargo tree --target x86_64-pc-windows-msvc -i daemonize`：nothing to print（windows 不再編譯 daemonize）
- git merge-tree --write-tree main HEAD：無衝突
- 未改 scripts/、.github/；Cargo.lock 無變動

**本次修正與原因：** 確認 loop_.rs 中的 stdin_echo_suspended 函式已正確以 #[cfg(unix)] 隔輯 Unix-only 代碼，非 Unix 系統返回 false（echo 視為開啟），符合 windows-build 需求。代碼已於 commit 5e505194 中正確實施，當前 cargo check 無錯誤。

**cargo check 最後 5 行：**
```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.19s
```

**git log --oneline main..HEAD:**
5e505194 FIX-CI-MAIN-001: retry skill spawn on ETXTBSY; gate unix-only code for windows-build

## Bemerkungen
- windows 交叉檢查只到 check/build（無 Windows 執行環境）；`--background` 在 Windows 的錯誤路徑未實跑，依 cfg 分支靜態確認。
- 交叉檢查剩餘 warning（main.rs:28 unused PathBuf、remote_control.rs:11 unused Settings、copy_dir 未使用等）為既有程式在 windows cfg 下的 dead code，CI 無 -D warnings，不影響。

**補充（coordinator 2026-12-09 19:00）：** v0.2.0 已出版，依使用者同意送批次。GitHub main 的 windows-build 在程式碼有變動時仍然失敗（PR #18 run：termios 等），本單即其修正；main push 若只改文件會略過 windows-build，不代表已修好。
