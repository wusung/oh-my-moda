**Task ID:** USAGE-v0.9.0-rc.1
**From:** pm（wD:pW）
**To:** platform（wD:pZ）
**Background:** v0.9.0-rc.1（部署 eddb77829）的 changelog 已合入 main（0efa950dd）。`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.9.0-rc.1 --dry-run` 回報：

`ANNOUNCE FAIL main:docs/usage.md 沒有使用方式教學段落：SA-249、SA-252、SA-254、SA-064、SA-067、D-009、D-021、SEC-ommd-env`

這 8 項在 changelog 都屬於使用者看得到的變化，announce 要求每一項在 main 的 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 都有教學段落，段落標題含該 Task ID。

**Scope:** 只改 `/home/ubuntu/Workspace/oh-my-moda/docs/usage.md`，為下列任務各補一段（標題格式比照既有段落，例：`### -p 也套用 --permission-mode（D-057）`）。內容依 v0.9.0-rc.1 實際行為撰寫，不得描述未實作的部分。

| Task ID | changelog 該行 | REQ／backlog |
|---|---|---|
| SA-249 | system prompt 注入目前工作目錄、平台、日期與 git 狀態 | REQ-238-environment-memory-injection |
| SA-252 | 建議程式碼變更時遵循專案既有風格（縮排、命名），不自動格式化 | REQ-242-code-conventions |
| SA-254 | 拒絕會破壞系統的指令並說明原因；deny 規則在所有權限模式（含 bypassPermissions）下都生效 | REQ-248-safety-refusal-boundaries |
| SA-064 | auth 子命令族（login／logout／status）管理 moda 端點憑證 | REQ-064-auth-command（已有 SA-084 段落時，可在同段補上 SA-064 標註） |
| SA-067 | auto-mode 子命令群組：檢視生效規則與內建預設、評估與重置 auto mode 規則 | backlog SA-067 |
| D-009 | deny／auto 權限路徑的訊息不再附上矛盾的「Manual 模式：需逐次核准」 | backlog D-009 |
| D-021 | `--fallback-model` 指定的模型全被政策剔除時，視為未設定，不再改用 settings 的 fallbackModel 鏈 | backlog D-021 |
| SEC-ommd-env | Bash 工具與 hook 子程序不再繼承 API 憑證等敏感環境變數；session 目錄權限改為 700 | backlog SEC-ommd-env |

**Acceptance Criteria:**
1. `docs/usage.md` 在 main 上有上述 8 段（或既有段落標題補上對應 Task ID）。
2. 補完後執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/announce.py v0.9.0-rc.1 --dry-run`，最後一行為 `ANNOUNCE OK v0.9.0-rc.1 → wD:p12（dry-run，未送出）`，貼在 Reply。
3. 不要執行不帶 `--dry-run` 的 announce；完成後回 PM（wD:pW），由 PM 送出版本更新。

**Notes:** 文件內容不得含金鑰或憑證路徑內容。

## Reply
- commit 7579431e6（只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md）：新增 6 段（SA-249、SA-252、SA-254、D-009、D-021、SEC-ommd-env）；既有段落標題補 ID：「ommd auth 子命令（SA-221 / SA-064 / REQ-221）」、「auto-mode 子命令群組（SA-087 / SA-067）」，auto-mode 段補四個子命令實際參數與行為。
- 內容皆對原始碼核實（environment_injection.rs、code_conventions.rs、safety_refusal.rs、d009_manual_reason.rs、cli tests d021、env.rs SENSITIVE_ENV_VARS／ensure_dir_700、auto_mode/*.rs）。
- 順帶更正：D-044 段原寫 `auto-mode config --label`，實際 `--label` 只在 `defaults`，已改正。
- SA-252 已知限制：風格偵測模組（code_conventions.rs）未接入 system prompt，usage 只寫「不自動重新格式化」與此限制，不宣稱自動偵測。
- dry-run：`ANNOUNCE OK v0.9.0-rc.1 → wD:p12（dry-run，未送出）`
**完成：** 2026-12-20 18:37

**Done（coordinator 代記 2026-12-20）：** platform 已於 18:37 完成（7579431e6，announce dry-run OK）；原結案行用「**完成：**」不在 work_audit 結案標記內，代補本行。
