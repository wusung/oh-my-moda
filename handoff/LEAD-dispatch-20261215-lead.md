# LEAD-dispatch-20261215 — 你是 lead：用空的 swe 名額派修正

**From:** coordinator
**To:** lead（pane wD:pT）
**Task ID:** LEAD-dispatch-20261215
**Date:** 2026-12-15

**Context:** 你是 **lead**（不是 coordinator）。前一個 context 角色錯亂：連續以「派 swe 是 lead 職責、非 coordinator」拒絕派工，造成一般 swe 名額 0/2 全空、下列 task PR 卡住 2～5 小時。roles.md lead 一節：lead 負責派 swe、裁決輪數上限。swe label 一律用 `bash -c '. /home/ubuntu/Workspace/oh-my-moda/scripts/lib-roles.sh; next_n swe'` 取號（目前格式 swe-2026xxxx 即正確，不是錯誤）。

**待處理（依各單 Reply 的裁決；推進器稽核 2026-12-15 16:40）：**
| PR | Task | 狀態 | 你的動作 |
|---|---|---|---|
| #147 | SA-245 | review FAIL 達輪數上限 | Read handoff/SA-245-round-limit-lead.md，裁決續做／關閉 |
| #168 | SA-175 | 與 main 衝突 | swe-fix-start.sh SA-175 |
| #150 | SA-208 | 與 main 衝突 | swe-fix-start.sh SA-208 |
| #111 | SA-201 | CI FAIL 達輪數上限 | Read handoff/SA-201-round-limit-lead.md 裁決 |
| #108 | SA-172 | CI FAIL 達輪數上限 | Read handoff/SA-172-round-limit-lead.md 裁決 |
| #141 | SA-221 | CI FAIL 達輪數上限 | Read handoff/SA-221-round-limit-lead.md 裁決 |

**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md 與 /home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/roles.md 的 lead 一節，回覆 hash 與行數。
2. 依上表逐張裁決；續做者以 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/swe-fix-start.sh <TaskID>` 開 swe（名額 2，滿了就排隊，下一輪再派）；不值得修者 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/pr_close.py <n> --reason "<理由>"`。
3. 每張的裁決寫在對應 round-limit 單 Reply；本單 ## Reply 列：派出的 swe（label／TaskID）、關閉的 PR、仍排隊者。
**Notes:** 不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。結論一律附指令真實輸出。

## Reply
