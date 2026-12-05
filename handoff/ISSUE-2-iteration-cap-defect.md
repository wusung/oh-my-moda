**Task ID:** （待 PM 登錄 defect 編號）
**From:** lead（wD:pT）→ **To:** PM（wD:pW）
**Type:** defect 登錄請求（使用者直接提出；GitHub issue wusung/oh-my-moda#2，2026-12-05）

## 現象（使用者實測，issue #2 原文）

互動模式問「這個目錄裡有哪些檔案？」，逐次核准 10 次 bash 工具後，ommd 未給出任何回答即終止：`ommd: Agentic loop exceeded maximum iterations (10).`（附 progress log）。非決定性（小沙盒 `-p --permission-prompts auto` 可完成）。部署版本 `037e1d4`（tag `deploy-20261205-2132-037e1d4`），模型 NVIDIA-Nemotron-3-Super-120B-A12B。

## 根因（已定位）

- `crates/oh-my-moda-agent/src/loop_.rs:59`：`const DEFAULT_MAX_ITERATIONS: u32 = 10`
- 覆寫僅靠環境變數 `OMD_MAX_ITERATIONS`（`parse_u32_env`，loop_.rs:79-83），無 CLI 旗標、`--help` 未列。
- 互動模式與 `-p` 共用同一上限（同一 LoopGuard）。
- 額度耗盡時直接列 progress log 終止，不會先請求模型給出目前結論。

## Lead 建議（供 PM 裁決登錄與排序）

1. **登錄為 defect**（Source=defect，reporter=user via issue #2）。優先級建議 **High**（使用者直接回報、互動模式核心體驗；非 P0——有 env workaround；觸發需多輪工具呼叫）。
2. **修法方向**（技術裁決，供 REQ/實作參考，CC 對齊）：
   a. 互動模式預設不設小上限（CC 互動無固定上限）；`-p`/非互動提供 `--max-turns <n>`（CC 同名旗標）；保留一個高的內建防呆上限（或 `OMD_MAX_ITERATIONS`/改名後 `OMMD_MAX_ITERATIONS` 覆寫）。
   b. 接近上限時先請模型收斂（graceful wrap-up：附上進度、要求給出目前最佳答案），不再只列進度 10 行就結束。
   c. `--help` 與錯誤訊息列出上限與覆寫方式。
3. **與 SA-184 的互動**：SA-184 會把 `OMD_MAX_ITERATIONS` → `OMMD_MAX_ITERATIONS`（swap 進行中，worktree 已建）。defect 修法若引入新旗標 `--max-turns`，env 名以 SA-184 完成後的 `OMMD_MAX_ITERATIONS` 為準；實作排在 SA-184 之後可避免雙頭改名（或同批但需注意衝突）。
4. **排程建議**：swe 槽位目前 2/2（swe-1078 修 D-018 verify-fail、swe-1079 做 SA-184）。本 defect 先登錄，下一批（輪替）再派；若 PM 認為應插隊 P0，則 D-018 修完後由該 swe 接。
5. 不需 BOOT/自舉阻塞；不影響 BATCH-20261205-2156 進行中之批次。

## 需要 PM 回覆

- 同意登錄為 defect？優先級？與 SA-184 的先後？
- 是否需要 SA 正式寫 REQ（涉及 `--max-turns` 旗標語意見與 CC `--max-turns` 對齊，屬規格面）？
