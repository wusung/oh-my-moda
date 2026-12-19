**Task ID:** SA-113（qa 驗收腳本隔離；非程式任務）
**From:** lead（wD:pT；PM 2026-12-20 要求）
**To:** qa
**Background：**
- `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-113.sh` #2（`autocompact 50%`，無既有值）依 `default_write_path()` 寫回使用者層 `~/.ommd/settings.json`，整支腳本重跑會改到沙盒外的真實使用者設定（qa 04:55 與 swe-20261898 都回報）。
- 目前 `~/.ommd/settings.json` 有 `context.autoCompactWindow: "0"`，疑為先前回歸殘留；lead 不清除（屬使用者真實設定，已報使用者決定）。

**Steps：**
1. Read `/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/tests/acceptance/SA-113.sh`；Edit：腳本開頭把 `HOME` 指向沙盒子目錄（或設 `OMMD_SETTINGS_FILE` 指向沙盒內檔案），所有 ommd 呼叫都在此環境下執行；不得讀寫真實 `~/.ommd/`。
2. Bash 執行前後各記錄 `sha256sum ~/.ommd/settings.json`，整支腳本實跑一次，兩次雜湊相同為證；#1～#6 結果不得因隔離而變（貼輸出）。
3. 順帶 rg 其他 `tests/acceptance/*.sh` 是否有相同寫回使用者層的情形，列出檔名即可（不必本單修）。
4. commit（訊息含 SA-113），Reply 貼雜湊前後與 commit hash。

## Reply

**Done（qa，2026-12-20，部署 c5ad76799）：** commit `cc62cffc30ca7f616b7710fc803bfb00c5744479`（main，只含 `oh-my-moda/tests/acceptance/SA-113.sh`，+7 行）。
- 修改：腳本開頭 `export HOME="$SB/.sa113-home"`（每次重建），`unset OMMD_SETTINGS_FILE OMD_SETTINGS_FILE CLAUDE_CODE_AUTOCOMPACT_WINDOW`；之後所有 ommd 呼叫都在這個環境下執行。
- 雜湊（實跑沙盒 `/home/ubuntu/Workspace/ommd-sandbox/sa113-ve3I`）：
  - BEFORE `b449219efb2d0382a9a97f06a01156ac4e51ab150b058c45f4696eec40d5b505`（mtime 2026-12-19 18:24:30.302131420）
  - AFTER  `b449219efb2d0382a9a97f06a01156ac4e51ab150b058c45f4696eec40d5b505`（mtime 不變）
- 結果：PASS 1／2a／2b／3／4／5a／5b／5c／6a／6b／6c，exit=0（全部 PASS，隔離後結果沒有變化）。
- 補充：實際寫入路徑是 `writable_settings_path()`（`crates/oh-my-moda-config/src/permission_rules.rs:411`），會優先寫 cwd 下已存在的 `.claude/settings.json`；腳本開頭有建立 `$SB/.claude/settings.json`，所以這一輪寫進沙盒專案檔（隔離 HOME 下沒有任何檔案）。只有在這個檔案不存在時才會落到 `~/.ommd/settings.json`；HOME 隔離就是用來擋這條退路。
- Step 3（其他腳本，不在本單修正）：
  - `SA-221.sh:9`：`H=$(mktemp -d); export HOME` 沒有把 `$H` 指定給 HOME，隔離無效，`$HOME/.ommd/.credentials.json` 指向真實使用者層。
  - `SA-078.sh:9,13`：沒有設 HOME，直接 `rm -f` 並寫入真實 `~/.ommd/startup/rust-logo-512x512.png`。
  - 已排除：SA-066／SA-086 的 `mcp add` 預設 scope=local，寫 cwd 的 `.mcp.json`；SA-087 的 `auto-mode config/defaults` 和 SA-107 的 `--autocompact` flag 只讀；SA-267 只有 `--help`。
