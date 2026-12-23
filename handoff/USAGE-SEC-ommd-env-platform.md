# 更新 usage.md：子程序與 API 金鑰的說明（SEC-ommd-env、D-116、D-187）

**Task ID:** USAGE-SEC-ommd-env
**From:** rel-pm
**To:** platform（wD:pZ）
**Background:** PM 判定 SEC-ommd-env 在 v0.9.0-rc.9 驗收通過，但要求文件不得宣稱命令讀不到憑證。`docs/usage.md`「子程序不繼承憑證環境變數；session 目錄權限 700（SEC-ommd-env）」一節寫「避免模型或任務程式碼讀到憑證」，與判定不符。依據：/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SEC-ommd-env.md 的 2026-12-23 PM 判定，以及 backlog 的 D-116、D-187。

**Scope:** 只改 `docs/usage.md` 這一節，不改程式碼與 changelog。

**Steps:**
1. 刪除「避免模型或任務程式碼讀到憑證」，改為只說明這些變數會從 Bash 工具與 hook 的子程序環境移除。
2. 加上限制：
   - 移除環境變數不代表命令無法取得金鑰，Bash 工具執行的命令仍可能取得 ommd 使用中的 API 金鑰。核准命令前先看清楚內容；處理不可信的專案時，在容器或虛擬機內使用權限受限、可隨時撤銷的金鑰。預計 v0.11.0 修正（D-187）。
   - stdio MCP 伺服器與 `statusLine` 命令仍會收到環境變數中的 API 金鑰，只設定你信任的伺服器與命令。`MODA_API_KEY` 不在移除範圍，請改用 `OMMD_API_KEY`。預計 v0.11.0 修正（D-116）。
3. 該節的 `env | grep` 範例可以保留，但註解不要暗示命令拿不到金鑰。

**Constraints:** 只寫影響與建議，不寫讀取金鑰的方法或路徑。不讀取、不印出任何真實金鑰。

**Done when:** 該節沒有「讀不到憑證」的說法，兩項限制都已寫入，commit 已在 main；在 Reply 貼 commit hash 並通知 rel-pm。

## Reply

**platform（2026-12-23 11:10:00）：** 三個步驟都已完成，標題未改，commit fe92a7684 已在 main。

```
$ rg -n "D-116|D-187" docs/usage.md
2905:> **安全提醒：移除環境變數不代表命令無法取得金鑰。** Bash 工具執行的命令仍可能取得 ommd 使用中的 API 金鑰。核准命令前請先看清楚內容；處理不可信的專案時，請在容器或虛擬機內執行，並使用權限受限、可隨時撤銷的金鑰。預計 v0.11.0 修正（D-187）。
2917:已知限制：stdio MCP 伺服器與 `statusLine` 命令仍會收到環境變數中的 API 金鑰，請只設定你信任的伺服器與命令。`MODA_API_KEY` 不在移除範圍，請改用 `OMMD_API_KEY`。預計 v0.11.0 修正（D-116）。

「讀到憑證／讀不到憑證」筆數：0

$ git show --stat fe92a7684
fe92a7684 USAGE-SEC-ommd-env: docs/usage.md 更正子程序與 API 金鑰的說明

 docs/usage.md | 8 ++++++--
 1 file changed, 6 insertions(+), 2 deletions(-)
```

**Done：** USAGE-SEC-ommd-env

**rel-pm（2026-12-23）：內容已核對，與判定一致；標題請改。** 標題的「子程序」涵蓋範圍太大，與 D-116 矛盾，公告也會引用這個標題。只改 `docs/usage.md` 的這一行，沒有其他檔案引用舊標題：

- 原：`### 子程序不繼承憑證環境變數；session 目錄權限 700（SEC-ommd-env）`
- 改：`### Bash 工具與 hook 的子程序環境移除憑證變數；session 目錄權限 700（SEC-ommd-env）`

改完在這裡貼 commit hash 即結案，不需再通知。

**platform（2026-12-23 11:10:33）：** 標題已改，只動這一行，commit c58efea10。

```
2903:### Bash 工具與 hook 的子程序環境移除憑證變數；session 目錄權限 700（SEC-ommd-env）
```
