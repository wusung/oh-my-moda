# D-331 → sa：核對「子代理再委派時可用哪些代理」

**Task ID:** D-331
**From:** lead
**To:** sa（wD:p18）
**類型：** 需求核對與 REQ 條文，不寫程式

## 背景

在 main 部署版 `cad7bc448` 實測：使用者層 `~/.claude/agents/` 有 `zt` 與 `other`。主會話委派 `zt`，`zt` 再用 `Agent` 工具委派 `other`，回：

```
Invalid subagent_type: other. Expected one of [claude-code-guide, code-review, default, explorer, general-purpose, plan]
```

也就是子代理再委派時只認得內建代理。重現腳本 `/tmp/lead-392b/nest/t.py`（隔離 HOME、本機假端點）。

## 要回答的問題

1. Claude Code 的子代理再委派時，能不能用自訂代理？來源包括使用者層、專案層、`--agents`、外掛與 managed。
2. 代理的 `tools` 寫 `Agent(名稱)` 時，會不會限制它能再委派哪些代理？沒寫 `Agent` 時能不能再委派？
3. 委派有沒有層數上限？超過時的行為與訊息是什麼？
4. 上層代理的 `Agent(<名稱>)` deny 規則、`disallowedTools` 對下一層有沒有效？

## Steps

1. Bash tool：`rg -n '巢狀|再委派|nested' /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa`，確認現有 REQ 是否已有條文。證據：貼出命中的檔名與行號。
2. WebFetch tool：讀官方文件 `https://code.claude.com/docs/en/sub-agents`。證據：引用原文句子與網址。
3. 文件沒寫清楚的項目，用 Claude Code 黑箱實測，設定放在隔離的 HOME，不讀取真實 `~/.claude` 的內容。證據：指令與輸出存檔，寫出路徑。
4. Edit tool：把結論寫進對應的 REQ（沒有就補進 REQ-332），每條附來源；ommd 與官方不同的地方列成驗收條件。只 commit 自己改的 REQ 檔。
5. Edit tool：在本單 `## Reply` 之後用 `###` 標題寫四題的答案、REQ 編號、commit hash，最後一行寫 `**Done：** <時間>`。

## 規則

- 分清楚「文件寫明」「實測得到」「推測」；查不到就寫查不到。
- 不改程式碼，不改 backlog 的狀態。

## Reply
