#!/usr/bin/env -S python3 -I
"""swe 名額的 Redo 保留與 Pending 可派數（2026-12-22 LEAD-MSG-redo-reserve；規則正本 reference/automation.md 規則 3）。

backlog 有 Redo 時保留一個 swe 名額給 Redo 專用 dev（使用者 2026-12-06）：
  reserve＝1：目前有 swe 在做 Redo（lib-roles.sh redo_active 非空）或有待派 Redo（redo_next 非空）；否則 0。
  free＝max(0, CAP − reserve − swe 數)：lead 可派 Pending 的名額。
呼叫方：pump.sh 規則 3（reserve，lead-spawn 推送門檻）、lib-roles.sh lead_msg（free＞0 才寫「swe 有空位」，訊息附可派數）、
watch-files.sh（backlog 更新時可派數為 0 不推 lead）。原本 lead_msg 只判斷 swe＜CAP，CAP−1 個 swe＋待派 Redo 時
lead 反覆收到「swe 有空位，請派工」（2026-12-22 swe=3/4）。

用法：lead_slots.py <swe 數> <CAP> [<redo_active 輸出>] [<redo_next 輸出>]
輸出：一行 `<reserve> <free>`（exit 0）；參數不是非負整數 → stderr `LEAD-SLOTS FAIL <原因>`（exit 2）。
"""
import sys


def slots(swe, cap, active="", nxt=""):
    """(reserve, free)。"""
    reserve = 1 if (active.strip() or nxt.strip()) else 0
    return reserve, max(0, cap - reserve - swe)


def main(argv):
    if not 2 <= len(argv) <= 4:
        print("LEAD-SLOTS FAIL 用法：lead_slots.py <swe 數> <CAP> [<redo_active>] [<redo_next>]", file=sys.stderr)
        return 2
    try:
        swe, cap = int(argv[0]), int(argv[1])
    except ValueError:
        swe = cap = -1
    if swe < 0 or cap < 0:
        print(f"LEAD-SLOTS FAIL swe 數與 CAP 須為非負整數：{argv[0]!r} {argv[1]!r}", file=sys.stderr)
        return 2
    reserve, free = slots(swe, cap, *argv[2:])
    print(reserve, free)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
