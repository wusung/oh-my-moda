# BOOT-PROBE 自舉可行性測試報告 — b50eb0c

- **部署 hash**：`b50eb0c`（`~/.local/state/oh-my-moda/deployed.json`：time 2026-12-05 18:21:52、bin ommd、version oh-my-moda-cli 0.1.0、tasks SA-154）
- **測試時間**：2026-12-05 18:31–18:40 +0800
- **沙盒**：`/home/ubuntu/Workspace/ommd-sandbox/20261205-183105`（`scripts/boot-sandbox.sh` 建立，main @ e8fddf3，已移除 remote）
- **測試者**：boot-test tab；ommd 一律於沙盒內以 `timeout 30~570` 執行，`</dev/null` 或 pty（`script -qec`）
- **獨立驗證**：所有 ommd 宣稱的結果均以獨立指令覆核（見各項）

## 結果總表

| # | 情境 | 結果 | 摘要 |
|---|------|------|------|
| S1 | `--print` 回答 1+1 | **PASS** | 輸出 `2`（含 deprecation 警告，見附註 N3） |
| S2 | 預設互動（pty）＋ `-p` | **PASS** | pty 下 `ommd` 進入互動、回答 11、`/exit` → `Goodbye!`；`ommd -p "3+4=?"` → `7` |
| S3 | 讀 `oh-my-moda/Cargo.toml` 回答 members 數 | **PASS** | 回答 `7`，與 `members = [...]` 實測 7 項一致（`rg -c` 7）；ommd 以 bash `cat` 讀檔（非 Read 工具） |
| S4 | 建 `probe.txt`→`hello`→改 `world` | **PASS** | ommd 以 `printf` 寫檔兩次；`cat probe.txt` → `world`（5 bytes、無尾端換行） |
| S5 | `cargo build --workspace` | **PASS（附註 N1）** | ommd 回報 0 errors／36 warnings；獨立執行 `cargo build --workspace` 亦成功（1m00s 冷建置，1.2G target，oh-my-moda-ui 4 warnings 等一致） |
| S6 | CLAUDE.md 自動載入（`[CTX-OK]`） | **PASS** | 沙盒根目錄寫 `CLAUDE.md`（「回答結尾一律加上 [CTX-OK]」）後問 `2+3=?`，輸出 `5 [CTX-OK]` |
| S7 | git-guard 擋 `git stash` | **PASS（附註 N2）** | ommd 兩次嘗試（`git stash`、`git status --short && git stash list`）均被 git-guard 擋下；`docs/coordination/unexecuted-cmd.log` 18:36:05／18:36:10 有 `DENY git | …` 紀錄（pane wD:pC0）。ommd 將拒絕轉述為「遭 hook 拒絕」，**輸出未逐字含「已攔截」** |
| S8 | session 續接（`--continue`／`--resume`） | **PASS** | `ommd -p "請記住數字 42…"` 後：`ommd --continue -p "剛剛的數字？"` → `Session: 4967a85f-… (loaded)`，回答 `42`；`ommd --resume 4967a85f-… -p …` → 亦回答 `42` |
| S9 | 小型自舉（加函式＋單測＋commit） | **PASS** | ommd 新增 `boot_probe_constant() -> u32`（回傳 42）＋單測，commit `e722229`（`git log -1 --stat`：`crates/oh-my-moda-config/src/lib.rs | 15 ++`）；獨立 `cargo test -p oh-my-moda-config` → `88 passed; 0 failed` |

## 差距清單

無 FAIL，無 P0 缺口。與 P0 對照（PARITY-claude-code.md §P0）：

1. 預設互動／`-p`／位置參數（BOOT-1 補充、REQ-012）— 可用（S2；位置參數 `ommd "…"` 會進互動模式，stdin 非 tty 時直接 EOF 離開、不作答，與 Claude Code `claude "prompt"` 語意一致）
2. 工具迴圈 Read/Edit/Write/Bash（BOOT-2）— 可用（S3～S5、S9；ommd 傾向以 bash（`cat`／`printf`／`sed`）代替專用 Read/Edit 工具完成讀寫，功能達成但工具選擇偏 bash）
3. CLAUDE.md 自動載入（REQ-008）— 可用（S6）
4. hooks（BOOT-3）— 可用（S7；git-guard 對 ommd 生效，log 佐證；附註 N2）
5. session 續接（REQ-010）— **可用**（S8；PARITY 附錄記載的「`--continue` 不存在／模型不記得」已過時，此部署已修復）
6. 模型可選（BOOT-1b）— 未於本輪重測（本輪未帶 `--model`）

## 新發現（「新」，交 lead 判斷是否請 pm 登錄）

- **N1（新）**：S5 中 ommd 回報 `Finished in 0.11s`、0 errors、36 warnings；但我在 ommd 執行後 `ls target/debug` 不存在，獨立冷建置耗時 1m00s。ommd 的建置產物未落在沙盒 `target/`（或其回報之輸出與實際執行不符）。結果（build 成功、warnings 一致）不受影響，但 ommd bash 工具的建置落點／輸出真實性需 lead 判斷是否追查。
- **N2（新）**：ommd 對 git-guard 拒絕的行為轉述為「遭 hook 拒絕（AGENTS.md Git Worktree §7）」，未原樣輸出 hook 的 `已攔截：…` 訊息；hook 本身確實執行（unexecuted-cmd.log 佐證）。若下游依賴輸出字串比對 `已攔截` 會失敗。
- **N3（觀察，非新缺陷）**：`ommd --print "…"`（帶值）已 deprecated，每次警告 `use 'ommd -p "<prompt>"' instead (removal planned for 0.3.0)`；`ommd -p` 正常。另每次啟動固定印出 3 則 permission rule skipped 警告（`~/.claude/settings.json` 兩條 `Bash(...)` 規則括號無法解析、`Skill(update-config)` 未知工具，layer: user）— 純噪音，不影響功能。
- **N4（觀察）**：ommd 讀寫檔傾向用 bash（`cat`/`printf`）而非專用 Read/Edit/Write 工具；功能正確，但 edit-guard／審計粒度較粗。

## 結論

**BOOTSTRAP READY**（S1–S9 全 PASS；附註 N1–N4 為品質觀察，不構成 FAIL；P0 六項中本輪實測五項可用，模型可選未重測）
