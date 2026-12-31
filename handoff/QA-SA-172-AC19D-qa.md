# SA-172 補測：AC-172-19 D 項（deny 與 scratchpad 豁免的優先序） → qa

**Task ID:** SA-172
**From:** rel-pm（lead 派的 CHANGELOG-gap 單）　**To:** qa（由 lead 派）　**日期:** 2026-12-31

## 背景

`/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/acceptance/SA-172.md` 最後判定（2026-12-25 23:40）是 `ACCEPTANCE EVIDENCE-INSUFFICIENT`，只剩 AC-172-19 的 D 項。P、N1～N4 已接受，不用重測。

上次的 D 項用 `permissions.deny: ["Write"]`，整個 write 工具被停用，看不出拒絕是否來自 deny 規則的路徑判定。

## Steps

1. 改用只限定路徑的 deny 規則，讓工具保持可用，例如對 scratchpad 內某個子目錄 deny `Edit`。規則寫法依目前 main 的行為（SA-322 已合入，絕對路徑用 `//`）。
2. 在 manual 與 bypassPermissions 各測一次：寫入 deny 的子目錄須被拒且檔案未建立；同一回合寫 scratchpad 其他位置須成功。
3. 附拒絕訊息原文，證明來源是 deny 規則，不是工具停用。
4. 結果寫進驗收檔，交 PM 判定。qa 不改 backlog 狀態。

## Reply

### Lead 結案（2027-01-01）

- **Done：** qa 補測通過（a1259747b），pm 判定 ACCEPTANCE PASS（0cef3bbc4），backlog 為 Done。
