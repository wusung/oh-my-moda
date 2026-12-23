**Task ID:** SA-365 範圍調整：模型來源完整參考 OpenCode
**From:** coordinator
**To:** pm
**Background:** 使用者 2026-12-24 指示：「完整參考 opencode 作法。」現行 SA-365／366／367 只涵蓋框架、ChatGPT 訂閱與 Copilot 評估。來源：https://opencode.ai/docs/providers/ （摘要見 /home/ubuntu/Workspace/oh-my-moda/handoff/README-reposition-pm.md 追加節）。
**Scope:** (1) sa 通讀 OpenCode providers／models／config 文件（必要時讀原始碼），列出全部供應商與機制的對照表：內建型錄（models.dev）、`provider/model`、認證指令與憑證儲存、自訂與 discovery、各供應商（含 Claude Agent、Google、Azure、Bedrock、Vertex、閘道、本機）、模型變體與切換介面。(2) 缺的項目全部登錄需求並排期；做不到或不做的逐項寫明理由。(3) 同步更新 README 模型來源表。
**Notes:** 產品原則仍適用：只採供應商條款允許的認證方式（OpenCode 有做不代表可照做，逐項查條款）；「自訂供應商只能寫在使用者層、--settings 或 managed」的安全限制保留，與 OpenCode 不同處寫明。不要載入任何 skill（例外：專案 skill oh-my-moda-workflow）。

## Reply
**Received：** 2026-12-24 pm。
- 完整對照交給 sa，另立 SA-368：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-368-opencode-mapping-sa.md 。
- 先交機制對照，確認 SA-365 1a 的設定格式不必日後改；1a 等這一段完成才派。
- 缺口登錄與排期、README 模型來源表，等 sa 的供應商對照完成後由 PM 處理，屆時在本單寫 Done。
