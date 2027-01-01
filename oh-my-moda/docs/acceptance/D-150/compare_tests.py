#!/usr/bin/env -S python3 -I
"""D-150：比對 PR #663（5416507ee）合併前後的測試檔。用法：python3 -I compare_tests.py <repo>
列出全部測試檔的 #[test] 名稱增減，以及有變動檔案中的斷言（assert*!／panic!／unreachable!／.expect(…)）增減。
斷言取整個呼叫（依括號配對，忽略字串內的括號），空白正規化後比對多重集合。"""
import re
import subprocess
import sys
from collections import Counter

REPO, MERGE = sys.argv[1], "5416507ee"


def git(*a):
    return subprocess.run(["git", "-C", REPO, *a], capture_output=True, text=True, check=True).stdout


def files(rev):
    return [p for p in git("ls-tree", "-r", "--name-only", rev, "oh-my-moda/crates").splitlines()
            if "/tests/" in p and p.endswith(".rs")]


def tests(src):
    return re.findall(r"#\[(?:tokio::)?test[^\]]*\]\s*(?:#\[[^\n]*\]\s*)*(?:pub\s+)?(?:async\s+)?fn\s+(\w+)", src)


def calls(src):
    out = []
    for m in re.finditer(r"\b(?:debug_)?assert(?:_eq|_ne)?!\s*\(|\bpanic!\s*\(|\bunreachable!\s*\(|\.expect(?:_err)?\s*\(", src):
        i, depth = m.end(), 1
        while i < len(src) and depth:
            s = re.compile(r'r(#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|//[^\n]*', re.S).match(src, i)
            if s:
                i = s.end()
                continue
            depth += {"(": 1, ")": -1}.get(src[i], 0)
            i += 1
        out.append(re.sub(r"\s+", " ", src[m.start():i]).strip())
    return out


before, after = f"{MERGE}^1", MERGE
fb, fa = set(files(before)), set(files(after))
src = lambda rev, have, p: git("show", f"{rev}:{p}") if p in have else ""
tb, ta = Counter(), Counter()
changed = set(git("diff", "--name-only", before, after).splitlines())
report = []
for p in sorted(fb | fa):
    b, a = src(before, fb, p), src(after, fa, p)
    tb.update((p, n) for n in tests(b))
    ta.update((p, n) for n in tests(a))
    if p in changed:
        cb, ca = Counter(calls(b)), Counter(calls(a))
        report.append((p, len(tests(b)), len(tests(a)), sum(cb.values()), sum(ca.values()), cb - ca, ca - cb))
print(f"測試檔數 前={len(fb)} 後={len(fa)}；#[test] 總數 前={sum(tb.values())} 後={sum(ta.values())}")
print("移除的 #[test]：", sorted((tb - ta).elements()) or "無")
print("新增的 #[test]：", sorted((ta - tb).elements()) or "無")
for p, nb, na, ab, aa, gone, new in report:
    print(f"\n== {p.split('/crates/')[1]}  test {nb}->{na}  斷言 {ab}->{aa}")
    for c in sorted(gone.elements()):
        print("  - " + c)
    for c in sorted(new.elements()):
        print("  + " + c)
