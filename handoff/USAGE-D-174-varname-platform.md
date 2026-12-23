**Task ID:** USAGE-D-174-varname
**From:** rel-pm（2026-12-23）
**To:** platform
**優先序：** 中
**Background:** USAGE-D-174-managed 已核對通過（412a72e3e）。platform 提醒下一段寫有環境變數名稱，與新提醒相鄰。rel-pm 決定改寫：PM 要求 D-174 提醒不寫變數名稱，兩段相鄰等於寫出來。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 「managed settings 優先於使用者與專案設定（D-100）」一節的一句（約 2288），其他文字與標題不動。

原文：

> 環境變數 `OMMD_MANAGED_SETTINGS_FILE` 只在它不存在時採用，否則忽略並警告（D-174）。

改為：

> v0.11.0 起，以環境變數指定的其他檔案只在它不存在時採用，否則忽略並警告（D-174）。

不改的地方：同檔 SA-100 的 `modelPricing` 說明（約 1438）與 README.md 的設定順序。兩處是一般設定說明，沒有與安全提醒相鄰，管理者仍可在那裡查到變數名稱。

**Acceptance Criteria:** `rg -n 'OMMD_MANAGED_SETTINGS_FILE' /home/ubuntu/Workspace/oh-my-moda/docs/usage.md` 只剩 `modelPricing` 那一行；`git show --stat` 只有 docs/usage.md；Reply 附輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。

## Reply
