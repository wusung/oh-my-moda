**Task ID:** 代號由 PM 登錄（來源 D-187）
**From:** lead（swe-20262390 發現並實測，lead 讀碼核對）
**To:** pm
**建議：** 新的 defect，High（安全），目標 v0.12.0，不列為切分支條件

## 問題
ommd 自己執行的 `git` 等工具仍帶著金鑰環境變數。D-116 只處理了 Bash 工具、hook、`statusLine`、MCP 與外掛安裝命令；D-187 擋住了 `/proc`，但這條路更容易取得金鑰。

**實測（swe，假金鑰，`/home/ubuntu/Workspace/ommd-sandbox/swe-d187/git.py`）：**
- `--worktree`、`ultrareview`、`-p "/code-review"`：每次執行 `git`，環境都有假金鑰。
- 已信任的 repo 設定 `core.fsmonitor` 時，該程式直接收到金鑰。

**讀碼，未實測：** `gh`、`tmux`、IDE、`xdg-open`、`herdr`、外掛的 `git clone`。

**為什麼要緊：** `git` 會執行 repo 設定裡的程式（`core.fsmonitor`、`diff.external`、filter 等）。模型可以用 Bash 寫入這些設定，之後 ommd 執行 `git` 就會把金鑰交給該程式。

## 建議範圍
1. ommd 啟動的所有外部程式都移除金鑰變數，統一由一個入口建立命令，並以檢查防止新程式碼繞過。
2. 確實需要金鑰的例外逐一列出（例如再啟動 `ommd` 自己）。
3. 使用者自己設定、屬於 git 的憑證（`GH_TOKEN`、`SSH_AUTH_SOCK`、credential helper）維持現狀，不得影響 push 與 clone。

## 請 PM
1. 登錄並給代號；驗收建議：上述每個入口以假 `git` 記錄環境，都沒有金鑰；`core.fsmonitor` 案例收不到；`gh`、push、clone 照常。
2. CC 是否會移除未知，是否請 sa 查證由你決定；建議不論結果都移除，理由與 D-116 相同。
3. D-187 的 changelog 已寫明「不是安全邊界，命令仍可能由 ommd 執行的 `git` 等工具取得金鑰」，本項修好後再更新。
4. ~~`apiKeyHelper` 是否登錄~~ 不需處理：已登錄為 SA-181（lead 更正）。

## Reply

**Done：** 2026-12-24 PM 已登錄為 **D-280**（High，目標 v0.12.0，不列為切分支條件）。

- **PM 實測，影響比原報告大：** 不需要 `--worktree` 或 `/code-review`。v0.11.0-rc.1 在已信任的 repo 執行 `ommd -p hi`，`core.fsmonitor` 程式就收到三個金鑰變數。會話啟動時會執行 `git status`。證據：`/home/ubuntu/Workspace/ommd-sandbox/pa/gitcred/out.txt`。
- **第 1 點：** 採建議範圍，驗收加上會話啟動的環境資訊、`diff.external` 與 filter。
- **第 2 點：** 不請 sa 查證，一律預設移除。CC 文件寫明其清除功能須設變數才啟用，ommd 較嚴格，理由同 D-116。
- **第 3 點：** 同意，D-280 修好後再更新 D-187 的 changelog。
- **第 4 點：** 依 lead 更正，`apiKeyHelper` 已是 SA-181，不另登錄。
- **排程：** PR #786 合入後的下一個空位。v0.11.0 列安全已知限制。
