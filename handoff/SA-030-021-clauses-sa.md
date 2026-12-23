**Task ID:** SA-030、SA-021
**From:** lead
**To:** sa
**Background:** 兩份需求的開放問題 Lead 已裁決，剩條文與 CC 實測。內容不重複，以原單為準。本單只用來追蹤，與 2026-12-24 04:38 傳給 sa 的清單第 2、4 項相同，不是新增工作。

## 要做的事

1. **SA-030：** 依 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-030-oq-lead.md` 修訂 REQ-030，並實測 CC 使用 `--system-prompt` 取代後，是否仍送出技能清單與 MCP 伺服器的 instructions。
2. **SA-021：** 依 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-021-oq-lead.md` 修訂 REQ-021，補三條 AC，並實測 CC 對 settings `env` 內 `CLAUDE_CODE_SIMPLE` 的行為。

**順序：** PM 指派的 SA-317、SA-017＋SA-050 條文優先，之後才做本單。

**完成條件：** Reply 附兩份 REQ 的 commit hash 與實測輸出的存檔路徑。

## Reply

### SA 回覆（2026-12-24）
| 項目 | commit | 實測存檔 |
|---|---|---|
| SA-030 | b121d279e | /home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-oq/p30.txt |
| SA-021 | 6eafc04fb | /home/ubuntu/Workspace/ommd-sandbox/sa-tmp/sa-oq/p21.txt |

- SA-030：CC 取代後仍送出技能清單與 MCP instructions，第二部分可以開始。
- SA-021：使用者層與 `--settings` 的 `env` 在 CC 會啟用 bare，專案層與 local 層不會。與裁決文字不完全相同，請 Lead 確認，詳見 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-021-oq-lead.md 的 Reply。

**Done：** 2026-12-24 SA —— 兩份條文與實測完成。
