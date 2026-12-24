#!/usr/bin/env -S python3 -I
"""出版計畫「本版不交付」標記（PM；2026-12-23 PROMOTE-GATE-not-delivered；只用標準庫）。

計畫檔 docs/releases/next.md 每個標記一行（release-plan.sh --not-deliver 寫入，不手改）：
  **本版不交付：** <TaskID>@<X.Y.0> <理由>
語意：PM 決定該任務不隨 v<X.Y.0> 正式版交付（不 revert 程式碼、不影響之後的 cherry-pick；hotfix 規則不變）。
  - promote_gate.py：主線 v<X.Y.0> 的門檻視該任務為已判定（不需晚於 rc 部署）；只對指定版號有效，其他線照舊。
    標記後狀態又變成 Deployed（已部署、等驗收）→ 標記不生效，照常擋。
  - release.sh 正式版報告（docs/releases/<rc>.md 的「正式版」行之後）另列「- 本版不交付：<ID>（<理由>）；…」（report 子命令）。
  - announce.py：正式版段落的功能清單不得列標記的任務，須寫在「### 本版不交付」小節（release_notes.UNDELIVERED_TITLE）。
寫入檢查（set）：TaskID 形狀＋在 backlog（task_ids.check）；版號須為主線 X.Y.0、尚未打正式版；
  狀態為 Deployed（main 上已 commit 的 backlog 或工作樹 backlog 任一）→ 拒絕（否則等於略過驗收）；新增須附理由。

用法：
  plan_undeliver.py set --root R --backlog B --plan P <TaskID@X.Y.0>… <理由…>   新增／更新（同一 TaskID@版號 取代理由）
  plan_undeliver.py set --root R --backlog B --plan P -<TaskID@X.Y.0>…          移除
      → stdout＝新的「本版不交付」欄位全文（release-plan.sh rewrite 用；空＝刪除該欄）；失敗印 `PLAN FAIL <原因>` exit 1；注意事項印 stderr。
  plan_undeliver.py report <X.Y.Z>     stdin＝計畫全文 → 「- 本版不交付：<ID>（<理由>）；…」（沒有標記不印）
"""
import os
import re
import subprocess
import sys

sys.path.append(os.path.dirname(os.path.abspath(__file__)))   # -I 不含腳本目錄
import backlog  # noqa: E402
import task_ids  # noqa: E402

FIELD = "本版不交付"
LINE_RE = re.compile(r"^\s*(?:[-*]\s*)?\*\*" + FIELD + r"(?:：\*\*|:\*\*|\*\*\s*[：:])\s*(\S+?)@(\d+\.\d+\.\d+)(?:\s+(.*?))?\s*$")
SPEC_RE = re.compile(r"^(-?)([A-Z][A-Za-z0-9.-]*)@(\d+\.\d+\.\d+)$")
MAINLINE_RE = re.compile(r"^(0|[1-9]\d*)\.(0|[1-9]\d*)\.0$")
PLAN_REF = "docs/releases/next.md"


class Fail(Exception):
    pass


def parse(text):
    """計畫全文 → [(TaskID, 版號, 理由)]（依出現順序，同一 TaskID@版號 取最後一行）。"""
    out = {}
    for ln in (text or "").splitlines():
        m = LINE_RE.match(ln)
        if m:
            out[(m.group(1), m.group(2))] = (m.group(3) or "").strip()
    return [(t, v, r) for (t, v), r in out.items()]


def for_version(text, ver):
    """{TaskID: 理由}：只取指定版號的標記。"""
    return {t: r for t, v, r in parse(text) if v == ver}


def show(repo, spec):
    try:
        p = subprocess.run(["git", "-C", repo, "show", spec], capture_output=True, text=True, errors="replace", timeout=60, check=False)
    except (OSError, subprocess.TimeoutExpired):
        return ""
    return p.stdout if p.returncode == 0 else ""


def released_plan(repo, ref, ver):
    """正式版用：<ref>:docs/releases/v<ver>-plan.md（打正式版時的計畫副本）＋<ref>:docs/releases/next.md 的聯集文字。"""
    return show(repo, f"{ref}:docs/releases/v{ver}-plan.md") + "\n" + show(repo, f"{ref}:{PLAN_REF}")


def fmt_line(t, v, r):
    return f"**{FIELD}：** {t}@{v} {r}"


def vkey(v):
    return tuple(int(x) for x in v.split("."))


def _status_problem(root, path, t):
    """Deployed（main 已 commit 或工作樹任一）→ 原因字串；否則 None。"""
    rel = os.path.relpath(path, root) if os.path.isabs(path) else path
    try:
        with open(os.path.join(root, rel), encoding="utf-8", errors="replace") as f:
            wt = backlog.status(f.read(), t)
    except OSError:
        wt = None
    committed = backlog.status(show(root, f"main:{rel}"), t)
    if "Deployed" in (wt, committed):
        return f"{t} 狀態為 Deployed（已部署、等驗收），不得標記本版不交付（等於略過驗收）：先完成驗收判定"
    return None


def _check_version(root, v):
    if not MAINLINE_RE.match(v):
        raise Fail(f"本版不交付只用於主線版號 X.Y.0（hotfix 規則不變）：{v}")
    p = subprocess.run(["git", "-C", root, "rev-parse", "-q", "--verify", f"refs/tags/v{v}"], capture_output=True, text=True, check=False)
    if p.returncode == 0:
        raise Fail(f"v{v} 已打正式版，不能再標記本版不交付")


def _latest_rc_ids(root, v):
    p = subprocess.run(["git", "-C", root, "tag", "-l", f"v{v}-rc.*", "--sort=-v:refname"], capture_output=True, text=True, check=False)
    tags = p.stdout.split()
    if not tags:
        return None, set()
    rep = show(root, f"main:docs/releases/{tags[0]}.md")
    m = re.search(r"^- 任務：(.*)$", rep, re.M)
    return tags[0], set(re.sub(r"（.*$", "", m.group(1)).split()) if m else set()


def set_markers(root, path, plan, argv):
    """→ 新欄位全文。argv：<spec…> [理由…]；spec 以 - 開頭＝移除。"""
    specs, rest = [], list(argv)
    while rest and SPEC_RE.match(rest[0].rstrip(",")):
        specs.append(SPEC_RE.match(rest.pop(0).rstrip(",")).groups())
    reason = " ".join(" ".join(rest).split())
    if not specs:
        raise Fail("--not-deliver 需要 <TaskID>@<X.Y.0>（取消：-<TaskID>@<X.Y.0>）＋理由")
    adds = [(t, v) for neg, t, v in specs if not neg]
    if adds and not reason:
        raise Fail("--not-deliver 標記須附理由（例：release-plan.sh --not-deliver SA-271@0.8.0 驗收 FAIL，改等後續重做）")
    if adds and len(adds) != len(specs):
        raise Fail("--not-deliver 新增與取消請分開執行")
    if not adds and reason:
        raise Fail(f"取消標記不需理由：{reason}")
    ids = task_ids.backlog_ids(path if os.path.isabs(path) else os.path.join(root, path))
    err = task_ids.check([t for _n, t, _v in specs], ids) if adds else ""
    if err:
        raise Fail(err.removeprefix("PLAN FAIL "))
    try:
        with open(plan, encoding="utf-8") as f:
            cur = {(t, v): r for t, v, r in parse(f.read())}
    except OSError:
        cur = {}
    for neg, t, v in specs:
        if neg:
            if cur.pop((t, v), None) is None:
                print(f"（注意：計畫沒有 {t}@{v} 的本版不交付標記，略過）", file=sys.stderr)
            continue
        _check_version(root, v)
        bad = _status_problem(root, path, t)
        if bad:
            raise Fail(bad)
        rc, rc_ids = _latest_rc_ids(root, v)
        if rc is None:
            print(f"（注意：v{v} 還沒有候選版；標記在該線出 rc 後才影響正式版門檻）", file=sys.stderr)
        elif t not in rc_ids:
            print(f"（注意：{t} 不在 {rc} 出版報告的「任務」，若它不是本線回移任務，門檻不看它）", file=sys.stderr)
        cur[(t, v)] = reason
    return "\n".join(fmt_line(t, v, cur[(t, v)]) for t, v in sorted(cur, key=lambda k: (vkey(k[1]), k[0])))


def report(text, ver):
    m = for_version(text, ver)
    return f"- {FIELD}：" + "；".join(f"{t}（{r or '未附理由'}）" for t, r in sorted(m.items())) if m else ""


def main(argv):
    if argv[:1] == ["report"] and len(argv) == 2:
        out = report(sys.stdin.read(), argv[1])
        if out:
            print(out)
        return 0
    if argv[:1] != ["set"]:
        print("PLAN FAIL 用法：plan_undeliver.py set --root R --backlog B --plan P <TaskID@X.Y.0…> <理由…>｜report <X.Y.Z>")
        return 1
    opts, rest, i = {}, [], 1
    while i < len(argv):
        if argv[i] in ("--root", "--backlog", "--plan") and i + 1 < len(argv):
            opts[argv[i]] = argv[i + 1]
            i += 2
        else:
            rest.append(argv[i])
            i += 1
    if len(opts) != 3:
        print("PLAN FAIL 用法：plan_undeliver.py set --root R --backlog B --plan P …")
        return 1
    try:
        print(set_markers(opts["--root"], opts["--backlog"], opts["--plan"], rest))
    except Fail as e:
        print(f"PLAN FAIL {e}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
