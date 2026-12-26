#!/usr/bin/env -S python3 -I
"""swe／rel-swe 名額的原子預約（TLA+ `CapRespected`，2026-12-26）。

起因：名額檢查與 `herdr tab create` 是兩個步驟。lead 的檢查在 herdr-prompt-guard.sh（PreToolUse），建 tab 在之後；
推進器的 swe-fix-start.sh／swe-redo-start.sh 同時檢查，兩邊都看到「還有一個名額」→ 超過上限。hook 無法把鎖持有到
指令執行完，所以改為在鎖內「檢查＋預約」：預約在 TTL 秒內算一個名額，之後失效（那時 tab 已在清單，或沒有建成）。

用法：herdr tab list --workspace wD | swe_slot.py --root R take <label> --cap N
  label 為 rel-swe-* → 只計 rel-swe-<數字>；其他 → 計所有 swe-*（非數字命名也佔名額，swe-ommd 除外；同 lib-roles.sh role_count）
  已開的 tab 與未失效的預約取聯集；本 label 自己的 tab 或預約不重複計。
輸出：`SWE-SLOT OK <n>/<cap>`（exit 0，n 含本次）｜`SWE-SLOT FULL <n>/<cap>`（exit 1）｜
  stderr `SWE-SLOT FAIL <原因>`（exit 2：參數錯誤、清單無法解析、寫不進去；呼叫端當成不能開）
狀態：docs/coordination/.pump/swe-slot.json（{label: epoch}），鎖 swe-slot.lock。
"""
import fcntl
import json
import os
import re
import sys
import time
from pathlib import Path

TTL = 60


def kind(label):
    """佔用哪一種名額：'rel'、'swe'；不佔名額 → None。"""
    if re.fullmatch(r"rel-swe-[0-9]+", label):
        return "rel"
    return "swe" if re.fullmatch(r"swe-.+", label) and label != "swe-ommd" else None


def used(tabs, held, label, now):
    """除了 `label` 以外，同一種名額中已開或已預約的 label。"""
    live = {k for k, t in held.items() if 0 <= now - t < TTL}
    return {x for x in set(tabs) | live if kind(x) == kind(label) and x != label}


def take(state, tabs, label, cap, now=None):
    """鎖內檢查並預約 → (是否取得, 使用中數量)。取得時數量含本次。"""
    now = time.time() if now is None else now
    state.parent.mkdir(parents=True, exist_ok=True)
    with open(state.with_suffix(".lock"), "w", encoding="utf-8") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        try:
            held = {str(k): float(v) for k, v in json.loads(state.read_text(encoding="utf-8")).items()}
        except (OSError, ValueError, AttributeError, TypeError):
            held = {}   # 沒有預約或檔案損壞：仍以開著的 tab 為準
        n = len(used(tabs, held, label, now))
        if n >= cap:
            return False, n
        held = {k: t for k, t in held.items() if 0 <= now - t < TTL}
        held[label] = now
        tmp = state.with_suffix(f".{os.getpid()}.tmp")
        tmp.write_text(json.dumps(held), encoding="utf-8")
        tmp.replace(state)
        return True, n + 1


def main(argv):
    try:
        if len(argv) != 6 or argv[0] != "--root" or argv[2] != "take" or argv[4] != "--cap" or not kind(argv[3]):
            raise ValueError("用法：swe_slot.py --root R take <swe label> --cap N（stdin：herdr tab list）")
        cap = int(argv[5])
        tabs = [str(t.get("label") or "") for t in json.load(sys.stdin)["result"]["tabs"]]
        ok, n = take(Path(argv[1]) / "docs/coordination/.pump/swe-slot.json", tabs, argv[3], cap)
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as e:
        print(f"SWE-SLOT FAIL {e}", file=sys.stderr)
        return 2
    print(f"SWE-SLOT {'OK' if ok else 'FULL'} {n}/{cap}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
