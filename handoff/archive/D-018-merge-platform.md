**Task ID:** D-018
**類型:** defect 修復（GitHub issue #1，P0）
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-018-echo-fix-swe.md
**分支:** `D-018-echo-fix`
**Worktree:** `/home/ubuntu/Workspace/oh-my-moda-wt/D-018-echo-fix`（git 根；程式碼在 `oh-my-moda/` 子目錄）
**Commits:** `01fbf68` `D-018: restore per-key echo in interactive mode (fix #1)`、`8f6e6dc` `D-018: restore blank line before assistant block (FR-154-01)`（修正輪，見下節）

## 問題與修法

互動模式打字無回顯、按 Enter 後整行一次印出（SA-154 的 session 級 ECHO-off 設計）。本修復依 Lead 裁示（2026-12-05）：**不再整個 session 關 ECHO**，stdin 維持 ICANON+ECHO 預設狀態，由核心線路規程逐鍵回顯並處理退格；程式不再手動補回顯。預打輸入於輸入當下被核心回顯一次，送出時程式不再重印，故無重複回顯；提交內容必定原樣送達（FR-154-04 維持、FR-154-05 以 issue #1 為準）。`--print`／非 TTY 路徑不經任何 echo 邏輯，行為不變；NFR-154-04（PretypeGate 64KB 上限）未動。

## cargo check --workspace 最後 5 行（真實輸出，exit=0）

```
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.14s
```

（以上為真實輸出尾段；`cargo check --workspace` exit code 0。末尾僅剩既有的 unused-dependency warnings，與本修復無關。`cargo check --workspace --all-targets` 亦通過，無 error；`cargo test` 未在本機執行，由 platform 批次執行。）

## git log --oneline develop..HEAD

```
8f6e6dc D-018: restore blank line before assistant block (FR-154-01)
01fbf68 D-018: restore per-key echo in interactive mode (fix #1)
```

## 修正輪（BATCH-20261205-2156 verify-fail，2026-12-05）

**verify-fail 原文：** `/home/ubuntu/Workspace/oh-my-moda/handoff/D-018-verify-fail.md`

**失敗測試（platform，`env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL cargo test --workspace --no-fail-fast`）：**

- `oh-my-moda-cli --test sa154_interactive_rendering`：`ac154_01_pretyped_line_echoed_once_and_answered`、`ac154_03_block_structure_and_exactly_once` 2 failed／5 passed；隔離重跑 3/3 皆紅（確定性失敗，非負載偶發）。卡在 `text.contains("\n\nassistant\n")`——kernel echo 下 `> ` 提示行不以換行結尾，`assistant_begin()` 原本只印一個 `\n`，不足以產生 FR-154-01 要求的區塊前分隔空行。
- `d018_input_echo`：4 passed（不變）。
- Lead 裁示：FR-154-01 仍為有效規格，不得刪改測試斷言；修法＝在 assistant 標記印出前補印一個 `\n`（僅互動 TTY 路徑）。

**本次修正（`8f6e6dc`）：**

- `crates/oh-my-moda-cli/src/render.rs` `assistant_begin()`：在 `> ` 提示行尚未以換行終結的前提下，先補印一個 `\n` 終結提示行、再印一個 `\n` 作 FR-154-01 分隔空行，然後才印 `assistant` 標記。函式已原生只在互動 TTY 路徑執行（`interactive()` gate），`--print`／非 TTY／stdout 非 TTY 不受影響、不多印。`assistant_end()` 未動。不改 echo 邏輯、不改任何測試斷言。
- 未觸碰 SA-184、其他分支；未動 develop。

**`cargo check --workspace` 與 `--all-targets`（修正後，exit 0，真實輸出尾段）：**

```
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.91s
=== check --all-targets ===
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.87s
```

（僅既有 unused-dependency warnings；`cargo test` 依指示未由本機執行，由 platform 批次重跑：`env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL cargo test -p oh-my-moda-cli --test sa154_interactive_rendering` 需 7 passed，`d018_input_echo` 維持 4 passed。）

## 改了哪些檔與原因

- `crates/oh-my-moda-cli/src/render.rs` — 移除 session 級 ECHO 關閉機制：刪除 `EchoGuard`（含 `suspend()`／Drop／atexit／SIGINT-SIGTERM-SIGHUP handler）、`stdin_echo_suspended()`、`echo_suspended()`、`echo_input_line()`、`SAVED_TERMIOS`/`SUSPENDED`/`ATEXIT_REGISTERED`。保留 `interactive()`／`prompt()`／`assistant_*`／`PretypeGate`（NFR-154-04）。模組文件改寫為 D-018 行為（核心回顯、無重印）。
- `crates/oh-my-moda-cli/src/main.rs` — `main()` 不再建立 `EchoGuard`；互動迴圈送出後不再手動補回顯（核心已於輸入當下回顯）；`replay_user_messages` 的閘從 `!echo_suspended()` 改為 `!interactive()`（TTY 已回顯，避免重印；非 TTY 行為不變）；session picker 移除手動回顯分支；`loop_.rs` 權限提示在 ECHO 常開情況下本就不補印（無行為變更）；過時 ECHO 註解更新。
- `crates/oh-my-moda-agent/src/loop_.rs` — 僅更新註解（行為不變：`stdin_echo_suspended()` 直接讀 termios，ECHO 常開時回 false，y/n 由核心回顯）。
- `crates/oh-my-moda-cli/tests/sa154_interactive_rendering.rs` — PTY harness 不再預先關閉 slave ECHO（原設計配合全 session 關 ECHO）；`ac154_multi_line_pretype_in_order` 的排序斷言改為核心回顯語意（預打行在首個 assistant 標記前已回顯；兩則模型請求各帶一行 `2+3=?`）。其餘 SA-154 測試語意不變（echo 恰好一次斷言在 ECHO 常開下仍成立）。
- `crates/oh-my-moda-cli/tests/d018_input_echo.rs`（新增）— 4 個 PTY 回歸測試，見下 AC 對應：
  1. `d018_per_key_echo_visible_before_enter` — Enter 前 slave 端即可讀到已回顯的 `ab`（AC-1）。
  2. `d018_backspace_edits_line` — `2+3=?`＋退格＋`!` 送出，mock 端收到的請求 body 含 `2+3=!` 且不含 `2+3=?`；輸出含 `\x08`（核心回顯退格）（AC-1）。
  3. `d018_pretyped_input_not_double_echoed` — 提示出現前寫入 `2+3=?\n/exit\n`；輸出中 `2+3=?` 恰好出現一次；mock 收到 1 次呼叫且 body 含 `2+3=?`（FR-154-04/05，AC-2）。
  4. `d018_echo_restored_after_session_exit` — session 結束後以 `tcgetattr(slave)` 驗證 ECHO/ICANON 仍開啟，另以 `stty -F <slave> -a` 交叉驗證無 `-echo`（AC-3）。

## 已知限制 / 交接注意事項

- 本機**未執行** `cargo test`（依指示由 platform 批次執行）；新增 PTY 測試未經實機跑過，平台首跑若失敗請先檢查時序（`wait_for` 以 10–20s deadline 輪詢，mock 伺服器綁 127.0.0.1:0 隨機埠，HOME/OMD_SESSIONS_DIR 隔離於暫存目錄，理論上穩定）。
- `tests/d018_input_echo.rs` 自含 pty harness（libc 直接實作，與 sa154 測試同模式），不依賴外部 pty 套件。
- SA-154 歷史文件（`docs/test-reports/SA-154.md`、`docs/qa/SA-154.md`）描述舊的關 ECHO 設計，本次**未**更新（依 D-018 裁示，REQ-154 文件回補由 SA 統一處理）。
- `cargo check --workspace` 的 warning 全為既有 unused-dependency / unused-import（oh-my-moda-ui 等），非本次引入。

## 驗收條件（複製自交接單）

- AC-1 互動模式打字逐鍵可見、退格可修改（PTY 自動化測試覆蓋）。
- AC-2 模型輸出期間預打輸入不重複回顯；預打輸入提示出現後按原樣成為第一個輸入（FR-154-04 語意維持）。
- AC-3 session 結束後 ECHO 恢復（`stty -a` 驗證）。
- AC-4 `--print`／非 tty 路徑行為不變（既有測試全綠）。
- AC-5 `cargo test --workspace` 全套 0 failed（`env -u ANTHROPIC_MODEL -u ANTHROPIC_DEFAULT_SONNET_MODEL -u ANTHROPIC_DEFAULT_OPUS_MODEL -u ANTHROPIC_DEFAULT_HAIKU_MODEL`）。
- AC-6 PTY 測試納入測試套件並在此環境可跑（不可只留手動步驟）。
