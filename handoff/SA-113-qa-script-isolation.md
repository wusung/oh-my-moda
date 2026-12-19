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
