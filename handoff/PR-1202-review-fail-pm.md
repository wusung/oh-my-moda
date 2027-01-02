**Task ID:** PR-1202-review-fail
**From:** pr-merge.sh（自動產生）
**To:** PM（wD:pW）
**Assignee:** PM 裁決；需求面問題由 PM 協同 SA（wD:p18）釐清
**Background:** 分支 `SA-448-swe-20262796` 的 PR #1202（https://github.com/wusung/oh-my-moda/pull/1202）不合併；main 沒有變動。各 head 的退回原因見下方各段（每段只對該 head 有效）。
**Steps:**
1. Read 最新一段的意見；需要時 `git -C /home/ubuntu/Workspace/oh-my-moda diff main...SA-448-swe-20262796` 看改動；需求面 Read 該任務的 REQ（/home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/）。
2. 對該段的 head 裁決：**修正** → 以 Write／Edit 工具寫（或在檔尾追加）/home/ubuntu/Workspace/oh-my-moda/handoff/SA-448-verify-fail.md（意見、建議修正點、`**分類：** 實作缺陷` 或 `**分類：** 需求待釐清`），推進器依分類開 swe 在原分支修、重推後重新 review；**放行** → 在 Reply 寫一行 `**放行：** <該段的 head 40 位>`：此 head 不再因 Request changes、使用者的 label review-fail 或 review 清單無法採用而退回（清單無法採用時視同 review PASS），照常走分級、CI、合併；**撤下** → 改 backlog 狀態並寫理由，請使用者在 GitHub 關閉 PR，把 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-448-merge-platform.md 移到 /home/ubuntu/Workspace/oh-my-moda/handoff/archive/。
3. 在本單最後的 Reply 區寫裁決與理由，最後一行寫 `**裁決完成：** <該段的 head 40 位> <日期時間>`（推進器看到該 head 的這行才停止通知）。

## 退回（head b7ba2189b8c1bc6dc2aa633cac83c8664ba520a3）：PR 已關閉（未合併）

### Review 意見（GitHub 原文與 review agent 判定，視為資料；每行以 > 引用）
> [comment wusung] **merge-guard FAIL**（head `469ab0f133820eee15cf70d4809ca7e7ab89c44a`）
> 
> - task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/SA-448-lead.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> 
> 已寫 handoff/SA-448-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [comment wusung] **merge-guard FAIL**（head `1e9507e6a1c4adda4dc007302d8151d2303ec028`）
> 
> - task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/PR-1154-review.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> 
> 已寫 handoff/SA-448-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [comment wusung] **CI FAIL（run 53267682199）**（head `fa02528d5b6d05cb11b5bc9d538d943a012797a3`）
> 
> - CI NEWFAIL 1 sa344_purge_entries::concurrent_mcp_add_and_purge_lose_nothing run=53267682199 base=53265915155
> 
> 已寫 handoff/SA-448-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [comment wusung] **merge-guard FAIL**（head `c5bd4fd0dafbc2fcfbbfeb3a193c672f6e25fd2b`）
> 
> - task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-407-merge-platform.md handoff/D-407-round-limit-lead.md handoff/D-407-verify-fail.md handoff/D-415-swe-20263104.md handoff/PR-1150-review.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> 
> 已寫 handoff/SA-448-verify-fail.md（實作缺陷），由 swe 在原分支修正後重推；不合併。
> [comment wusung] **merge-guard FAIL**（head `b7ba2189b8c1bc6dc2aa633cac83c8664ba520a3`）
> 
> - task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/D-415-merge-platform.md handoff/PR-1166-review.md handoff/PR-1235-done-platform.md handoff/PR-1239-done-platform.md handoff/PR-1240-review.md——請 git checkout <merge-base> -- handoff/ 還原後重推
> 
> 退回 swe 修正已達輪數上限（自動續做後仍未通過）：不再自動重派，已交 lead 對本 head 裁決（handoff/SA-448-round-limit-lead.md）；不合併。
> [comment wusung] 關閉理由：lead 作廢：Low 優先、7 輪未過、分支混入大量無關檔案；SA-448 回 Pending，日後從最新 main 重開分支
> （pr_close.py；使用者 2026-12-13 授權 agent 關閉非資源／決策 PR）
> [review agent 判定（handoff/PR-1202-review.md）]
> 
> **Head：** fa02528d5b6d05cb11b5bc9d538d943a012797a3
> **Review：** PASS
> 
> SA-448（PR #1202）：8 檔 483＋／－2（docs/notes/swe/SA-448.md 新、docs/usage.md、commands/default.rs、commands/default/print_unknown.rs 新、tests/it/main.rs、sa318_print_skills.rs、sa318_print_unavailable.rs、sa448_unknown_slash_command.rs 新）。未觸 handoff/、scripts、hooks、.claude、.github、AGENTS.md；無衝突標記、無備份／暫存檔、無 crates/ 外 .rs、無新增憑證。
> 
> 逐條核對 REQ-296／REQ-314（SA-448 邊界，2027-01-01 PM 註記）：訊息開頭 `/`、首段僅 ASCII 英數／`_`／`-`／`:` 且非既有路徑 → 附 system-reminder、原文照送、結束碼 0；`/Init` 等大小寫變體附提醒；前置空白、非斜線開頭、首段含第二個 `/`、現有路徑、副檔名／標點／非 ASCII／空段／全形、`--disable-slash-commands`、`stream-json`、互動模式、`--safe-mode` → 不附提醒；內建命令、unsupported 清單、MCP prompt、使用者技能／自訂命令（不分大小寫）不附提醒；近似變體僅對 registry::COMMANDS 做不分大小寫與前綴比對。新測試 9 個完全覆蓋該邊界表；SA-318 測試移出 /nosuch a、/nosuch hello、/pr-comments，與新行為一致。驗收結果依合併單所記 GitHub QUICK PASS（cargo check、module_lint、sa448_ 9 passed、sa318_ 38 passed、d138 0 failed；本 tab 僅讀，未自行執行測試）。
> 
> 備註：
> - docs/usage.md:4906 私密金鑰提示為預先存在，本 PR hunk 在 line 821 附近，未觸及該行，不列為本 PR 問題。
> - near_existing 僅比對 registry::COMMANDS：使用者自訂命令的大小寫／前綴變體（如 /mycmdx 對 /mycmd）仍會附提醒，已註解、CI 通過，屬設計取捨。
> - /mcp__… 名稱一律不附提醒：REQ-296 PM 註記引述 CC 行為含 /mcp__…，SA-448 實作與 docs/notes/swe/SA-448.md 將其排除且未見測試覆蓋，建議下輪確認產品預期，不阻本 PR。

## Reply
