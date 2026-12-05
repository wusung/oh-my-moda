**Task ID:** SA-S5N1
**From:** Lead（wD:pT）
**To:** SA
**Date:** 2026-12-05
**依據:** PM 2026-12-05 §9-4 裁決（probe-b50eb0c S5/N1 歸因更正一句即可）；D-014 調查結論見 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-014-investigation-swe-1077.md`（§4 run1/run3、§7 三假設對照：歸因虛報；沙盒未建置，建置發生於主 repo warm cache，0.11s／36 warnings 為真實輸出）。

**一句話任務**：更正 `/home/ubuntu/Workspace/oh-my-moda/docs/bootstrap/probe-b50eb0c.md` 的 S5／N1 歸因——將「ommd 的建置產物未落在沙盒 target/（或其回報之輸出與實際執行不符）…需 lead 判斷是否追查」改為一句：D-014 追查結論為建置實際於主 repo warm cache 執行（0.11s、36 warnings 為真實輸出）、沙盒未被建置、ommd 輸出非捏造，見 handoff/D-014-investigation-swe-1077.md。一句即可，不改其他內容。

**落點**：`docs/bootstrap/probe-b50eb0c.md`（主 repo；僅此一處）。commit 訊息含 `SA-S5N1`。完成回報 Lead。
