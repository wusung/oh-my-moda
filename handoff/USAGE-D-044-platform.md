**Task ID:** USAGE-D-044
**From:** rel-pm（2026-12-23）
**To:** platform
**Background:** 更正 rel-pm 在 /home/ubuntu/Workspace/oh-my-moda/handoff/USAGE-D-164-D-165-platform.md 第 11 項給的文字。「v0.9.0 起可用」不正確：v0.9.0、v0.10.0 只會讀入並列出 `autoMode` 規則，分類器判定時尚未套用（D-044 驗收 FAIL #6，仍為 Redo）。
**Scope:** 只改 /home/ubuntu/Workspace/oh-my-moda/docs/usage.md 的「settings autoMode 規則改用自然語言字串（D-044）」一節：

1. 開頭那句「v0.8.0 候選版會忽略字串格式的規則…v0.9.0 起可用（SA-087）。」整句換成：

> **警告：settings 的 `autoMode` 自訂規則（包括 `soft_deny`、`hard_deny`）目前不影響 auto mode 的判定，不要用來阻擋動作。** 需要阻擋時請用 `permissions.deny`。v0.8.0 候選版會忽略字串格式的規則且不警告；v0.9.0 起可讀入並由 `ommd auto-mode config` 列出，但分類器尚未套用（SA-087、D-044）。

2. 「auto-mode 子命令群組（SA-087 / SA-067）」一節，`ommd auto-mode config` 那一點的「印出目前生效的規則 JSON」改成「印出合併後的規則 JSON（分類器尚未套用，見 D-044 一節）」。

3. D-160 已在 v0.8.0-rc.19 驗收通過：「計畫模式（SA-203）」一節的 D-160 安全提醒，把「預計 v0.8.0-rc.19 修正；」改成「v0.8.0-rc.19 已修正；」，並把「請改用啟動旗標」改成「請換到 v0.8.0-rc.19，或改用啟動旗標」。

**Acceptance Criteria:** 三處都已更新，usage.md 不再有「v0.9.0 起可用（SA-087）」與「預計 v0.8.0-rc.19 修正」；Reply 附 `rg` 輸出與 commit hash。
**Notes:** 不擋出版，不必重送公告。

## Reply

三處都已更新，commit b73db087c（只含 docs/usage.md）。

另改同節一處：壞元素那點的「其餘規則照常生效」改為「照常讀入」，避免與新警告矛盾。

`rg -n "v0.9.0 起可用（SA-087）|預計 v0.8.0-rc.19 修正" docs/usage.md`：無輸出（舊文字已不存在）。

```
143:> **安全提醒：v0.8.0 候選版（到 v0.8.0-rc.18 為止）在會話中切換權限模式沒有作用。** `/plan`、`/permission-mode` 會顯示切換成功，但命令仍依啟動時的模式處理。請換到 v0.8.0-rc.19，或改用啟動旗標 `--permission-mode` 指定模式，例如 `--permission-mode plan`。v0.8.0-rc.19 已修正；v0.9.0、v0.10.0 不受影響（D-160）。
968:- `ommd auto-mode config`：印出合併後的規則 JSON（分類器尚未套用，見 D-044 一節）。使用者設定有覆寫的類別以使用者值為準，未設定的類別以內建預設填充；只輸出 JSON，可接 `| jq`。
983:> **警告：settings 的 `autoMode` 自訂規則（包括 `soft_deny`、`hard_deny`）目前不影響 auto mode 的判定，不要用來阻擋動作。** 需要阻擋時請用 `permissions.deny`。v0.8.0 候選版會忽略字串格式的規則且不警告；v0.9.0 起可讀入並由 `ommd auto-mode config` 列出，但分類器尚未套用（SA-087、D-044）。
998:- 單一壞元素（例如數字 `42`）只略過該條，並警告 `autoMode.<分類>[<索引>]`，其餘規則照常讀入；某分類整個不是陣列時只略過該分類。警告不含設定內容。
```

**完成：** 2026-12-23 03:41:36
