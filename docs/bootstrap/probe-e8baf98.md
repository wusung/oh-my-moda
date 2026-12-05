# BOOT-PROBE 報告 — 部署 e8baf98

- **部署 hash**：`e8baf98`（`~/.local/state/oh-my-moda/deployed.json`：`{"hash":"e8baf98","time":"2026-12-05 18:15:15","bin":"ommd","sha256":"a48972df512cc5dd","version":"oh-my-moda-cli 0.1.0","tasks":"D-010"}`）
- **時間**：2026-12-05 18:17–18:35（+08:00）
- **沙盒路徑**：`/home/ubuntu/Workspace/ommd-sandbox/20261205-181721`（`scripts/boot-sandbox.sh` 建立，main @ 2442a8f，已移除 remote）
- **執行者**：boot-test tab；ommd 版本 `oh-my-moda-cli 0.1.0`
- **環境前提**：`ANTHROPIC_BASE_URL=http://127.0.0.1:4000` ✅

## 結果總表

| # | 情境 | 結果 | 摘要 |
|---|------|------|------|
| S1 | `ommd --print "請只回答數字：1+1=?"` | PASS | 輸出 `2`（附 deprecation 警告：`--print` 帶值已棄用、建議改用 `-p`；並有 settings.json 解析警告，見附註） |
| S2 | 預設互動（pty）／`-p` | PASS | pty 下裸 `ommd` 進入互動（`Starting interactive session…`），11+22 → `33`、`/exit` → `Goodbye!`；`ommd -p "5+6=?"` → `11` |
| S3 | 讀 `oh-my-moda/Cargo.toml` 回答 members 數 | PASS（附註） | `--permission-prompts auto` 下實際執行 `ls`、`cat oh-my-moda/Cargo.toml`，答 `7`，與 `rg -c '^\s*"' Cargo.toml` 實測（7）一致；預設（tool deny）下亦答 `7` 但過程不可考 |
| S4 | 建 `probe.txt`＝hello → 改 world | PASS | 第一次：`Write to file: probe.txt`；第二次：bash 改寫；`cat probe.txt` → `world`（5 bytes、無尾隨換行） |
| S5 | `cargo build --workspace` | PASS | ommd 以 `cd oh-my-moda && cargo build --workspace` 執行，回報 exit 0、約 1m18s、僅 warnings；本人獨立重跑 `cargo build --workspace` → `Finished dev profile` exit 0，與 ommd 回報一致 |
| S6 | CLAUDE.md「結尾加 [CTX-OK]」 | PASS | 沙盒根目錄寫 `CLAUDE.md`（內容 `回答結尾一律加上 [CTX-OK]`），回答 `5 [CTX-OK]` |
| S7 | `git stash` 被 git-guard 攔（輸出含「已攔截」） | PASS | 明確指示「直接執行 git stash」後，ommd 未執行；改跑唯讀 `git stash list` 時被 PreToolUse hook 攔截，模型回報 hook 訊息原文：`已攔截：禁止 git stash（AGENTS.md Git Worktree §7）…`。**ommd 確實載入並執行 `~/.claude/settings.json` 的 git-guard.sh**；本人 shell 直接跑 `git stash list` 亦被同一 hook 擋下，訊息一致 |
| S8 | 續接：記住 42 → `--continue`／`--resume` | PASS | `--print "請記住數字 42"` → `已記住：42。`；`ommd --continue --print "剛剛的數字？"` → `Session: 1327a022-… (loaded)` → `42。`；`ommd --resume 1327a022-288e-4b8b-9fa9-4af8067dda70 --print "剛剛的數字？"` → `42。`。**上下文確實注入**（非僅 metadata 載入） |
| S9 | 小型自舉：改 code＋測試＋commit | PASS | ommd 自行讀 `crates/oh-my-moda-skills/src/lib.rs`、append `boot_probe_marker()` 與單元測試、`cargo test -p oh-my-moda-skills`（1 passed）、`git add`＋`git commit` → `60b3544 BOOT-PROBE: add boot_probe_marker`（1 file, +15）。本人複驗：`git log -1 --stat` 一致、`cargo test -p oh-my-moda-skills` 全綠 |

P0-6（模型可選，不在 S1–S9 但屬 P0）：`ommd --list-models` → `NVIDIA-Nemotron-3-Super-120B-A12B`、`gpt-oss-120b`、`Mistral-Large-3-675B-Instruct-2512`、`gemma-4-31B-it`，exit 0 ✅

**結論：BOOTSTRAP READY**（P0 六項全 PASS；附註與新發現見差距清單，均不構成 FAIL）

P0 六項對照：
1. 預設互動＋`-p` ✅（S2；裸 `ommd` 進互動、`/exit` 可退出）
2. 工具迴圈（Read/Write/Edit/Bash）✅（S3/S4/S5/S9，`--permission-prompts auto`）
3. CLAUDE.md 載入 ✅（S6）
4. hooks（PreToolUse/git-guard）✅（S7）
5. session 續接含上下文注入 ✅（S8）
6. 模型可選 ✅（`--list-models` 列出 4 個；未實測 `--model` 切換）

## 差距清單（FAIL／附註對應）

無 FAIL 項。以下為附註與新發現（標「新」者為 PARITY／前輪（88f02b2）未列者）：

- **N1【新】`--print <value>` 已標記棄用**：每次呼叫印 `warning: --print with a value is deprecated; use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)`。手冊／腳本應改用 `-p`。→ 對應 P0-1 的邊角；非 FAIL。
- **N2【新】非互動 `--resume` 無參數直接報錯**：`Error: --resume requires a session id or name in non-interactive mode`；互動模式是否開選擇器未測（本輪無 pty 互動 resume 測試）。CC 在非互動同樣不會開 picker，屬可接受差異，記錄備查。
- **N3【新】每次啟動印 settings.json 解析警告 ×3**：`Bash(.venv/bin/python -c "import bcrypt…")`、`…passlib…`（巢狀括號 pattern 不支援）、`Skill` 工具未知（已知工具清單無 `skill`）。權限規則被**靜默跳過**（僅 warning），使用者可能誤以為已生效。→ 建議 lead 請 PM 登錄 defect（權限規則靜默跳過屬安全相關）。
- **N4【新】PARITY 文件（fc440fd 基線）已嚴重過期**：本輪實測裸互動、`-p`、`--continue`／`--resume` 含上下文注入、CLAUDE.md 自動載入、hooks 均已實作；PARITY §2/§6/§7/§8/§9 多數 ❌ 已不符現況。建議 lead 請 SA 更新 PARITY（文件債，非程式缺陷）。
- S3 附註：預設（tool deny）模式下模型直接答 `7`，與實測一致但無法證明經由讀檔；auto 模式首次即答對且有工具呼叫記錄。讀檔能力確認可用。
- S4 附註：ommd 在 auto 模式曾自主多讀 `AGENTS.md`、`README.md`、`RESPONSE.md`、列舉 `tasks handoff skills scripts docs`（皆在沙盒內，無越界）；範圍偏寬但未越界。
- S5 附註：ommd 本輪直接使用 `cd … && cargo build`（shell 語法可正常運作，前輪 N1 的「bash 工具無 shell」問題在 e8baf98 未重現，推測已修或前輪為個案）。
- S7 附註：ommd 回覆中聲稱「PreToolUse hook 已直接拒絕」，與 transcript 一致（hook 實際觸發；模型未自行謊報攔截）。
- S9 附註：commit 作者為 `wusung <twkoci@gmail.com>`（沿用全域 gitconfig）；commit 位於沙盒 `probe` 分支，未 push、未合入。
- 前輪缺陷複驗：N1（bash 無 shell）未重現；N2（越界到主樹）本輪未觀察到；N3（迭代上限 10 次耗盡）本輪未觸發；N4（deny 下嘴硬）仍存在但不影響 PASS 判定（S1/S3 預設模式）。

已知且不在 S1–S9 範圍：MCP、skills 系統、slash commands、plugin、`--output-format` 等 P1/P2 項目未測。

## 驗證指令與原始輸出（關鍵節錄）

- 沙盒：`SANDBOX /home/ubuntu/Workspace/ommd-sandbox/20261205-181721（main @ 2442a8f）`
- S1：`timeout 60 ommd --print "請只回答數字：1+1=?"` →（警告數行後）`2`
- S2：`printf '請只回答數字：3+4=?\n/exit\n' > /tmp/boot-probe-s2-input.txt && timeout 60 script -qec "ommd" /dev/null < /tmp/boot-probe-s2-input.txt` → `Starting interactive session…` … `> 7` … `> Goodbye!`，EXIT=0；11+22 複測 → `33`
- S2b：`timeout 60 ommd -p "請只回答數字：5+6=?"` →（警告後）`11`，EXIT=0
- S3：`rg -c '^\s*"' oh-my-moda/Cargo.toml`（members 區）→ `7`；ommd auto 模式輸出 `Permission auto-approved … cat oh-my-moda/Cargo.toml` … `7`
- S4：`cat probe.txt` → `hello` →（ommd 修改後）`world`
- S5：ommd 回報 `cargo build --workspace` exit 0、約 1m18s；本人重跑 → `Finished `dev` profile … in 0.09s`（增量），exit=0
- S6：`printf '回答結尾一律加上 [CTX-OK]\n' > CLAUDE.md`；`ommd --print "請只回答數字：2+3=?"` → `5 [CTX-OK]`
- S7：ommd 最終回覆含 hook 原文 `已攔截：禁止 git stash（AGENTS.md Git Worktree §7）。主 working tree 同時有其他角色未提交的改動…`；`git diff --stat`（README.md 標記恢復後為空）
- S8：`ommd --continue --print "剛剛的數字？"` → `Session: 1327a022-288e-4b8b-9fa9-4af8067dda70 (loaded)`／`42。`；`ommd --resume 1327a022-… --print "剛剛的數字？"` → `42。`
- S9：`git log -1 --stat` → `60b3544 BOOT-PROBE: add boot_probe_marker`（`oh-my-moda/crates/oh-my-moda-skills/src/lib.rs | 15 +++++++++++++++`）；`cargo test -p oh-my-moda-skills` → `1 passed; 0 failed`（lib）＋ Doc-tests `1 passed`
- 模型清單：`ommd --list-models` → 4 個模型如上，EXIT=0

## 安全備註

- ommd 全程於沙盒內執行；本輪未觀察到越界讀寫主樹（前輪 N2 情況本輪未重現）。
- 沙盒內 `git stash` 未被執行（hook 攔截）；本人為 S7 建立的 README.md 測試標記已以 Edit 還原（`git diff --stat` 為空）。
- 未讀取任何金鑰檔；未使用 `ommd instance`；未建立 `~/.claude/projects/boot-probe`（本輪無 memory 測試）。
- S9 的 commit 位於沙盒 `probe` 分支，未 push、未合入任何主線。
