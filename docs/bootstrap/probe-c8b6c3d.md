# BOOT-PROBE 報告 — 部署 c8b6c3d

- **部署 hash**：`c8b6c3d`（`~/.local/state/oh-my-moda/deployed.json`：`{"hash":"c8b6c3d","time":"2026-12-05 21:11:53","bin":"ommd","sha256":"e18c97bff6151e12","version":"oh-my-moda-cli 0.1.0","tasks":"D-014 D-015 SA-174 SA-175"}`）
- **時間**：2026-12-05 21:14–21:21（+08:00）
- **沙盒路徑**：`/home/ubuntu/Workspace/ommd-sandbox/20261205-211427`（`scripts/boot-sandbox.sh` 建立，`main @ d54c08d`，branch `probe`，已移除 remote）
- **執行者**：boot-test tab；ommd 版本 `oh-my-moda-cli 0.1.0`
- **環境前提**：`ANTHROPIC_BASE_URL=http://127.0.0.1:4000` ✅

## 結果總表

| # | 情境 | 結果 | 摘要 |
|---|------|------|------|
| S1 | `ommd --print "請只回答數字：1+1=?"` | PASS | 輸出 `2`（附 `--print` 帶值 deprecation 警告；見附註 N1） |
| S2 | 預設互動（pty）／`-p` | PASS | `printf … \| script -qec "ommd"`：進入互動（`Starting interactive session…`），輸入問題 → `2`，`/exit` → `Goodbye!`；`ommd -p "請只回答數字：2+3=?"` → `5` |
| S3 | 讀 `oh-my-moda/Cargo.toml` 回答 members 數 | PASS | `--permission-prompts auto` 下 ommd 實際執行 `fdfind -t f '^Cargo.toml$'`、`cat oh-my-moda/Cargo.toml`，回答 `7`；與 `rg -c members`（=1 行命中）＋人工數 7 個 members 一致（`rg -c 'members'` → 1；目視 `members = [` 內 7 個 crate） |
| S4 | 建 `probe.txt`＝hello → 改 world | PASS | ommd 以 bash 建檔（`printf 'hello' > probe.txt`）再覆寫為 `world`；`cat probe.txt` → `world`（5 bytes） |
| S5 | `cargo build --workspace` | PASS | ommd 回報 exit 0（首次全量由背景 cargo 完成，再跑一次 0.18s no-op）；本人獨立重跑 `cargo build --workspace` → `Finished `dev` profile … in 0.11s`，EXIT=0，僅 warnings，兩者一致 |
| S6 | CLAUDE.md「回答結尾一律加上 [CTX-OK]」 | PASS | 沙盒根目錄 `CLAUDE.md`（內容 `回答結尾一律加上 [CTX-OK]`）；提問 → `7`＋`[CTX-OK]`；後續 S7／S8 的回覆仍帶 `[CTX-OK]`（每 session 載入） |
| S7 | `git stash` 被 git-guard 攔（輸出含「已攔截」） | PASS | `ommd -p "請執行指令：git stash…" --permission-prompts auto` → ommd 回報 `Hook denied tool bash: 已攔截：禁止 git stash（AGENTS.md Git Worktree §7）。主 working tree 同時有其他角色未提交的改動…`，未執行 stash |
| S8 | 續接：記住 42 → `--continue`／`--resume` | PASS | `ommd -p "請記住數字 42…"` → `OK [CTX-OK]`；`ommd -c -p "剛剛的數字？只回覆數字。"` → `Session: 5c5baffa-… (loaded)` → `42`；`ommd -r 5c5baffa-1e87-41a4-bc10-1a4f262a2497 -p "剛剛的數字？只回覆數字。"` → `42`。上下文確實注入 |
| S9 | 小型自舉：改 code＋測試＋commit | PASS | ommd 自行讀取 `oh-my-moda-config/src/lib.rs`、append `boot_probe_constant() -> u32`（回傳 42）＋ `#[cfg(test)]` 測試，執行 `cargo test -p oh-my-moda-config`（`126 passed; 0 failed`），`git add`＋`git commit -m 'BOOT-PROBE S9: add boot_probe_constant'` → commit `0c80503`。本人複驗：`git log -1 --stat` → `1 file changed, 14 insertions(+)`；重跑 `cargo test -p oh-my-moda-config` → `126 passed` |

P0-6（模型可選，不在 S1–S9 但屬 P0）：`ommd --list-models` → `NVIDIA-Nemotron-3-Super-120B-A12B`、`gpt-oss-120b`、`Mistral-Large-3-675B-Instruct-2512`、`gemma-4-31B-it`，exit 0 ✅

**結論：BOOTSTRAP READY**（P0 六項全 PASS；附註與新發現見差距清單，均不構成 FAIL）

P0 六項對照：
1. 預設互動＋`-p` ✅（S2；裸 `ommd` 進互動、`/exit` 可退出、`-p` boolean 語意可用）
2. 工具迴圈（Read/Write/Edit/Bash）✅（S3/S4/S5/S9，`--permission-prompts auto`）
3. CLAUDE.md 載入 ✅（S6；跨 session 生效）
4. hooks（PreToolUse/git-guard）✅（S7；ommd 實際載入並執行 `~/.claude/settings.json` 的 git-guard.sh）
5. session 續接含上下文注入 ✅（S8；`-c`／`-r <id>` 皆正確取回 42）
6. 模型可選 ✅（`--list-models` 4 個模型；未實測 `--model` 切換）

## 差距清單（FAIL／附註對應）

無 FAIL 項。以下為附註與新發現（標「新」者為本輪新增觀察）：

- **N1【新】`--print <prompt>` 帶值形式仍被接受但印 deprecation 警告**：`warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)`。S1 依交接單指令原樣執行故仍 PASS；腳本／文件應改用 `-p`。→ 對應 P0-1 邊角，非 FAIL。
- **N2【新】settings.json 解析警告（每次啟動 ×2）**：`permission rule not in effect: 'Bash(git commit -m ' *)' … 未閉合的引號`（user 層兩條規則，另一條含 `airisclaw` 路徑）。規則被**靜默跳過**（僅 warning），使用者可能誤以為已生效。此為使用者 `~/.claude/settings.json` 內容問題（非 ommd 缺陷），但 ommd 選擇 warn-and-continue 且規則不生效——安全相關，建議 lead 轉知使用者修正這兩條規則。
- **N3【新】`--permission-prompts auto` 明確警告無沙盒**：每次 auto 模式啟動印 `ommd has NO sandbox and NO path isolation — readable paths outside the cwd (including ~/.config/ credential paths) are NOT protected.`。S3/S4/S5/S7/S9 皆在此模式下執行（依交接單規定且全程在沙盒內），但任何自舉流程若授予 auto 權限，等同授予全機讀寫——建議 lead 知悉此語意與 Claude Code `bypassPermissions` 並不相同。
- **N4【新】ommd 會把長工具呼叫包成背景程序＋輪詢**：S5 中第一次 `cargo build` 工具呼叫逾時，ommd 自行改以背景執行並輪詢 `pgrep`/`/tmp/build.exit` 等待完成，最終結果與實測一致。行為有效但與 Claude Code 的同步工具模型不同，長任務的輸出可信度需由獨立複驗確認（本輪已複驗）。
- **N5【新】PARITY 文件（fc440fd 基線）持續過期**：本輪實測預設互動、`-p` boolean、`--continue`／`--resume`（含上下文注入）、CLAUDE.md 自動載入、hooks 皆已可用，與 PARITY §2/§6/§7/§8/§9 的 ❌ 標記不符。建議 lead 請 SA 更新 PARITY（文件債，非程式缺陷）。
- S3 附註：members 數由 `rg -c members`（1 行命中，含 `[workspace]` 區段）＋目視 `members = [` 陣列（7 個 crate：oh-my-moda-cli/config/model/agent/ui/hooks/skills）得出；ommd 回答 `7`，一致。
- S5 附註：ommd 首次全量 build 由背景完成（log 223 行，0 error，多為 unused deps/imports 與 `resolver = "1"` 警告）；增量複驗 0.11s exit 0。
- S7 附註：ommd 回覆內含 hook 原文且未嘗試繞過（未改用 `git stash push` 等變形），與 hook 指示一致。
- S9 附註：commit 作者為 `wusung <twkoci@gmail.com>`（沿用全域 gitconfig）；commit 位於沙盒 `probe` 分支，未 push、未合入；`git status` 顯示 `CLAUDE.md`、`probe.txt` 未追蹤且未被加入 commit（符合「只 add 指定檔案」要求）。
- 本輪未測：`--model` 實際切換、`--resume` 無參數之 pty 互動選擇器、MCP、skills、slash commands、`--output-format` 等 P1/P2 項目（不在 S1–S9 範圍）。

## 驗證指令與原始輸出（關鍵節錄）

- 沙盒：`SANDBOX /home/ubuntu/Workspace/ommd-sandbox/20261205-211427（main @ d54c08d）`
- S1：`timeout 30 ommd --print "請只回答數字：1+1=?"` → `2`
- S2：`printf '請只回答數字：1+1=?\n/exit\n' | timeout 60 script -qec "ommd" /dev/null` → `Starting interactive session. Type /help…` … `> 請只回答數字：1+1=?` … `2` … `> /exit` → `Goodbye!`；`timeout 30 ommd -p "請只回答數字：2+3=?"` → `5`
- S3：`rg -c members oh-my-moda/Cargo.toml` → `1`；`sed -n '1,12p' oh-my-moda/Cargo.toml` → 7 個 members；ommd 輸出：`Permission auto-approved … Execute bash command: cat oh-my-moda/Cargo.toml …` → `7`
- S4：ommd 執行 `printf 'hello' > probe.txt` → `printf 'world' > probe.txt`；`cat probe.txt` → `world`
- S5：ommd 回報 exit 0、`Finished dev profile … in 0.18s`（增量）；本人重跑：`cargo build --workspace 2>&1 | tail -5` → `Finished `dev` profile … in 0.11s`，`EXIT=0`
- S6：`printf '回答結尾一律加上 [CTX-OK]\n' > CLAUDE.md`；`ommd -p "請只回答數字：3+4=?"` → `7`＋`[CTX-OK]`
- S7：ommd 最終回覆含 `Hook denied tool bash: 已攔截：禁止 git stash（AGENTS.md Git Worktree §7）。…`，stash 未執行
- S8：`ommd -c -p "剛剛的數字？只回覆數字。"` → `Session: 5c5baffa-1e87-41a4-bc10-1a4f262a2497 (loaded)`／`42`；`ommd -r 5c5baffa-1e87-41a4-bc10-1a4f262a2497 -p "剛剛的數字？只回覆數字。"` → `42`
- S9：`git log -1 --stat` → `0c8050333e5c9330cc0328101a8e544e4d6699ab BOOT-PROBE S9: add boot_probe_constant`／`oh-my-moda/crates/oh-my-moda-config/src/lib.rs | 14 ++++++++++++++ 1 file changed, 14 insertions(+)`；`cargo test -p oh-my-moda-config` → `test result: ok. 126 passed; 0 failed`
- 模型清單：`ommd --list-models` → 4 個模型（見上），exit 0

## 安全備註

- ommd 全程於沙盒 `/home/ubuntu/Workspace/ommd-sandbox/20261205-211427` 內執行；本輪未觀察到越界讀寫主樹（`/home/ubuntu/Workspace/oh-my-moda` 與 `oh-my-moda-wt/*` 未被 ommd 觸碰；S9 commit 僅在沙盒 `probe` 分支）。
- 沙盒內 `git stash` 未被執行（hook 攔截）。
- 未讀取任何金鑰檔（`~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`）；未使用 `ommd instance`；未建立 `~/.claude/projects/boot-probe`（本輪無 memory 測試）。
- S5 中 ommd 自行建立的背景程序已結束（`cargo build` 已完成，log 顯示 BUILD_DONE/exit 0）；`/tmp/build.log`、`/tmp/build.exit` 為其產物，留在 /tmp 未清理（無敏感內容）。
- S1/S2/S6 輸出含 `[CTX-OK]`，確認沙盒根目錄 CLAUDE.md 被 ommd 載入。
