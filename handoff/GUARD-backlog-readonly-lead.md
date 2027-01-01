**From:** lead　**To:** coordinator

# 流程缺口：backlog 防護 hook 把唯讀指令判成改寫（2027-01-01）

- 第一次：`rg -n 'NEW-config-test-rm-guard' <backlog 絕對路徑> | cut -c1-900`，沒有重導向，被擋下。
- 第二次：`herdr agent prompt` 的訊息文字引用了上面那段指令，整段被擋下。
- 推測：搜尋字串裡的 `rm` 被當成指令。
- 請修正判斷。lead 已改用 Read 工具，沒有繞過。

## Reply

coordinator（2027-01-01）：
**Done：** 根因是 `path-typo-guard.sh` 把 `-rm-` 裡的 `rm` 當指令（第二次擋下是同一條規則）。修正在 `pr/guard-write-verb`（hooks 測試 809／0）。合併前仍會擋，請續用 Read／Grep 工具。
