#!/usr/bin/env -S python3 -I
"""swe 同時上限（CAP）動態調整（使用者 2026-12-13：「給我指令 以後讓我可以動態改這個數量」）。

資源上限屬使用者決策：只給使用者用；moda／ommd-moda agent 工作階段（ANTHROPIC_BASE_URL 或 OMMD_BASE_URL
＝http://127.0.0.1:4000，同 lib-roles.sh is_agent_session）執行 set → FAIL。
設定檔：<root>/docs/coordination/.pump/swe-cap（gitignore；內容一個 1～9 的整數）。
讀取方：lib-roles.sh（CAP：pump.sh、patrol.sh、swe-redo-start.sh、herdr-prompt-guard.sh）、work_audit.py swe_cap()。
檔案不存在或內容不合法 → 預設 DEFAULT（2）。改完下一輪推進器／hook 即生效，不需重啟。

自動模式（使用者 2026-12-27：「swe 加減，用自動的。如果限流開始就降到2，如果可以就加到4」）：
`auto <下限>-<上限>` 由使用者開啟並給範圍；推進器每輪執行 `tick`，依 NIM 限流器狀態檔（adaptive_rpm.py 寫的
nim-rate.json）在範圍內調整，看實際排隊而非金鑰是否滿速（2026-12-28：舊帳號金鑰持續被限流時，其他金鑰夠用也永遠升不回去）：
SLOW_WINDOW 秒內有 SLOW_DOWN 個以上請求排隊過久（slow，≥30 秒）→ 降到下限；連續 UP_AFTER 秒沒有任何排隊過久、
且各把合計速率 ≥ UP_RATE → 升到上限；介於中間、狀態檔讀不到或內容不合法（含舊版沒有 slow 欄位）→ 不變。使用者 `set`／`reset` 會關閉自動模式（手動值優先）。
降上限不會關掉已開的 tab：tick 輸出通知 lead 停放或接續，由推進器 push 送出（同一次調整只送一次）。

用法：python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_cap.py [show]
      python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_cap.py set <1-9>
      python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_cap.py reset      （刪設定檔，回預設）
      python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_cap.py auto <下限>-<上限>
      python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/swe_cap.py tick <pane>  （推進器用；輸出 0～1 行 key<TAB>冷卻秒<TAB>pane<TAB>訊息）
根目錄：本檔所在 repo（測試以環境 OMMD_TEST_ROOT 注入）。
最後一行：SWE-CAP <n>（show；預設時附「（預設）」，自動模式附「（自動 <下限>-<上限>）」）| SWE-CAP SET <舊>→<新> | SWE-CAP AUTO <下限>-<上限> | SWE-CAP FAIL <原因>（exit 0／0／1；參數錯誤 exit 2）
"""
import json
import os
import re
import sys
import time
from pathlib import Path

DEFAULT = 2
VALID = re.compile(r"[1-9]")
RANGE = re.compile(r"([1-9])-([1-9])")
UP_AFTER = 1800        # 沒有排隊過久要持續多久才升（避免一恢復就加人、又被限流）
UP_RATE = 20.0         # 升到上限所需的合計速率（每分鐘）；swe 4 個時實測尖峰 19～23 次（2026-12-27 限流前）
SLOW_WINDOW, SLOW_DOWN = 600, 5   # 10 分鐘內 5 個請求排隊過久＝開始壅塞
NOTICE_KEEP = 21600    # 調整後多久內持續輸出通知（lead 忙碌時推進器下一輪再送；同一 key 只送一次）
NOTICE_COOL = 2592000


def root():
    return Path(os.environ.get("OMMD_TEST_ROOT") or Path(__file__).resolve().parents[2])


def cap_file(r):
    return Path(r) / "docs" / "coordination" / ".pump" / "swe-cap"


def read_cap(r):
    """(上限, 是否來自設定檔)。"""
    try:
        s = cap_file(r).read_text(encoding="utf-8").strip()
    except OSError:
        return DEFAULT, False
    return (int(s), True) if VALID.fullmatch(s) else (DEFAULT, False)


def pump_file(r, name):
    return cap_file(r).with_name(name)


def write(f, text):
    f.parent.mkdir(parents=True, exist_ok=True)
    tmp = f.with_name(f".{f.name}.tmp")
    tmp.write_text(text, encoding="utf-8")
    tmp.replace(f)


def auto_range(r):
    """使用者設定的 (下限, 上限)；沒開自動或內容不合法 → None。"""
    try:
        m = RANGE.fullmatch(pump_file(r, "swe-cap-auto").read_text(encoding="utf-8").strip())
    except OSError:
        return None
    lo, hi = (int(m[1]), int(m[2])) if m else (1, 0)
    return (lo, hi) if lo <= hi else None


def nim_rate():
    """(合計速率, 排隊過久的 epoch 清單)；讀不到或不合法 → None。"""
    p = os.environ.get("NIM_RATE_STATE") or os.path.expanduser("~/.local/state/oh-my-moda/nim-rate.json")
    try:
        d = json.loads(Path(p).read_text(encoding="utf-8"))
        rate, slow = float(d["rate"]), [float(t) for t in d["slow"]]
    except (OSError, ValueError, KeyError, TypeError):
        return None
    return (rate, slow) if rate >= 0 else None


def read_json(f):
    try:
        d = json.loads(f.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}
    return d if isinstance(d, dict) else {}


def jam_count(slow, now):
    return sum(1 for t in slow if now - t < SLOW_WINDOW)


def congested(now=None):
    """NIM 排隊壅塞中（同 tick 的降級條件）；狀態檔不可用 → False。swe_ommd_dispatch.py 與 throttle-check 共用。"""
    nim = nim_rate()
    return bool(nim) and jam_count(nim[1], time.time() if now is None else now) >= SLOW_DOWN


def tick(r, pane, now):
    rng = auto_range(r)
    if rng is None:
        return
    lo, hi = rng
    f = pump_file(r, "swe-cap-auto-state")
    st = read_json(f)
    old, _ = read_cap(r)
    new, why, nim = old, "", nim_rate()
    if nim:
        rate, slow = nim
        jam = jam_count(slow, now)
        if any(now - t < UP_AFTER for t in slow) or rate < UP_RATE:
            st.pop("calm_since", None)
        if jam >= SLOW_DOWN:
            new, why = lo, f"NIM 排隊壅塞（10 分鐘內 {jam} 個請求等超過 30 秒，合計速率每分鐘 {rate:g} 次）"
        elif rate >= UP_RATE and not any(now - t < UP_AFTER for t in slow) and now - st.setdefault("calm_since", now) >= UP_AFTER:
            new, why = hi, f"NIM 連續 {UP_AFTER // 60} 分鐘沒有排隊過久（合計速率每分鐘 {rate:g} 次）"
    if new != old:
        write(cap_file(r), f"{new}\n")
        log(r, f"swe 上限 {old} → {new}（自動：{why}）")
        st["change"] = {"at": int(now), "old": old, "new": new, "why": why}
    write(f, json.dumps(st, ensure_ascii=False) + "\n")
    c = st.get("change")
    if c and now - c["at"] < NOTICE_KEEP:
        todo = ("進行中的 swe 超過上限時，依優先序在排後面的派工單檔尾寫「**停放（lead 裁決）：** NIM 限流」，由推進器關 tab（worktree 保留）；先不要派新單"
                if c["new"] < c["old"] else "請接續先前因 NIM 限流停放的派工單（派新單，沿用原 worktree），再派其他工作")
        print(f"swe-cap-{c['at']}\t{NOTICE_COOL}\t{pane}\tswe 上限自動調整 {c['old']} → {c['new']}：{c['why']}。{todo}。")


def agent_session():
    return "http://127.0.0.1:4000" in (os.environ.get("ANTHROPIC_BASE_URL", ""), os.environ.get("OMMD_BASE_URL", ""))


def log(r, msg):
    p = Path(r) / "docs" / "coordination" / "patrol.log"
    try:
        with open(p, "a", encoding="utf-8") as fh:
            fh.write(f"{time.strftime('%F %T')} [swe-cap] {msg}\n")
    except OSError:
        pass


def main(argv):
    r = root()
    cmd = argv[0] if argv else "show"
    if cmd == "show" and len(argv) <= 1:
        n, own = read_cap(r)
        rng = auto_range(r)
        print(f"SWE-CAP {n}" + ("" if own else "（預設）") + (f"（自動 {rng[0]}-{rng[1]}）" if rng else ""))
        return 0
    if cmd == "tick" and len(argv) == 2:
        tick(r, argv[1], time.time())
        return 0
    if cmd == "throttle-check" and len(argv) == 2:
        try:
            cap = int(argv[1])
        except ValueError:
            print("SWE-CAP FAIL cap 須為整數：throttle-check <cap>", file=sys.stderr)
            return 2
        rng = auto_range(r)
        if rng is None:
            return 1   # 非自動模式：不 throttled
        # exit 0＝在下限且正在壅塞，不推新 Pending 派工；只是上限為 2 但沒有排隊時照常派（2026-12-28：空名額閒置、回歸修復單 5 小時沒人派）
        return 0 if cap == rng[0] and congested() else 1
    m = RANGE.fullmatch(argv[1]) if cmd == "auto" and len(argv) == 2 else None
    if m and m[1] <= m[2]:
        if agent_session():
            print("SWE-CAP FAIL swe 上限屬使用者決策（資源上限），agent 工作階段不得修改")
            return 1
        write(pump_file(r, "swe-cap-auto"), f"{argv[1]}\n")
        log(r, f"swe 上限改為自動 {argv[1]}（使用者以 swe_cap.py auto）")
        print(f"SWE-CAP AUTO {argv[1]}")
        return 0
    if cmd not in ("set", "reset") or (cmd == "set" and (len(argv) != 2 or not VALID.fullmatch(argv[1]))) or (cmd == "reset" and len(argv) != 1):
        print("用法：swe_cap.py [show] | set <1-9> | reset | auto <下限>-<上限> | tick <pane>", file=sys.stderr)
        return 2
    if agent_session():
        print("SWE-CAP FAIL swe 上限屬使用者決策（資源上限），agent 工作階段不得修改")
        return 1
    old, _ = read_cap(r)
    f = cap_file(r)
    for name in ("swe-cap-auto", "swe-cap-auto-state"):
        pump_file(r, name).unlink(missing_ok=True)   # 手動值優先：關閉自動模式
    if cmd == "reset":
        f.unlink(missing_ok=True)
        new = DEFAULT
    else:
        new = int(argv[1])
        write(f, f"{new}\n")
    log(r, f"swe 上限 {old} → {new}（使用者以 swe_cap.py {cmd}）")
    print(f"SWE-CAP SET {old}→{new}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
