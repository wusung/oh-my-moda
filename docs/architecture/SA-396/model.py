"""SA-396 列模型的原型：以 design.md 的規則重播 probe.py 的按鍵，與 CC 2.1.357 的實測輸出比對游標位置與文字。
用法：python3 -I model.py <cc 輸出目錄> <probe.py>。只處理沒有佔位符的情境。"""
import ast, re, sys, unicodedata
def w(c): return 0 if unicodedata.combining(c) else 2 if unicodedata.east_asian_width(c) in 'WF' else 1
def wrap(t, avail):
    """回傳 [(start, stop, next)]；stop 是 End 的目標。"""
    rows, start, i, n = [], 0, 0, len(t)
    while True:
        used, j, space = 0, start, None       # space：本列最後一個可折行的位置（空白之後）
        while j < n and t[j] != '\n':
            c = t[j]
            if c == ' ':
                j += 1; used += 1; space = j; continue   # 空白懸掛，不觸發折行
            if used + w(c) > avail: break
            if w(c) == 2 and j > start: space = j        # 全形字之前可折
            used += w(c); j += 1
            if w(c) == 2: space = j                      # 全形字之後可折
        if j >= n: rows.append((start, n, n)); return rows
        if t[j] == '\n': rows.append((start, j, j + 1)); start = j + 1; continue
        cut = space if space and space > start else j
        rows.append((start, cut - 1 if t[cut - 1] == ' ' else cut, cut)); start = cut
def locate(rows, t, c, avail):
    r = max(i for i, x in enumerate(rows) if x[0] <= c)
    return r, min(avail, sum(map(w, t[rows[r][0]:c])))
def press(k, t, c, goal, avail):
    rows = wrap(t, avail); r, col = locate(rows, t, c, avail); s, stop, nx = rows[r]
    if k in ('\x1b[A', '\x1b[B'):
        q = r + (1 if k[-1] == 'B' else -1); goal = col if goal is None else goal
        if not 0 <= q < len(rows): return t, c, goal
        p = [x for x in range(rows[q][0], rows[q][1] + 1) if locate(rows, t, x, avail)[0] == q and locate(rows, t, x, avail)[1] <= goal]
        return t, max(p), goal
    if k == '\x1b[D': c = max(0, c - 1)
    elif k == '\x1b[C': c = min(len(t), c + 1)
    elif k == '\x01': c = t.rfind('\n', 0, c) + 1
    elif k == '\x05': c = (t + '\n').find('\n', c)
    elif k == '\x1b[H': c = s if c > s else rows[max(0, r - 1)][0]
    elif k == '\x1b[F': c = stop if c < stop else rows[min(len(rows) - 1, r + 1)][1]
    elif k == '\x15':
        a = s if c > s else c if c == 0 else c - 1 if t[c - 1] == '\n' else rows[r - 1][0]
        t, c = t[:a] + t[c:], a
    elif k == '\x0b':
        b = stop if c < stop else min(len(t), c + 1); t = t[:c] + t[b:]
    elif k == '\x7f': t, c = t[:max(0, c - 1)] + t[c:], max(0, c - 1)
    else:
        k = k.replace('\x1b[200~', '').replace('\x1b[201~', ''); t, c = t[:c] + k + t[c:], c + len(k)
    return t, c, None
src = open(sys.argv[2]).read(); ns = {}
exec(src[src.index('L, R, U'):src.index('cols, rows, keys')], ns)
SKIP = {'placeholder-wrap', 'esc-then-b', 'alt-unknown'}
bad = total = 0
for name, (cols, height, keys) in ns['S'].items():
    if name in SKIP: continue
    shots = re.split(r'(?m)^--- (.+?)  cursor=\((-?\d+),(\d+)\) hidden=\w+\n', open(f'{sys.argv[1]}/{name}.txt').read())[1:]
    shots = [(ast.literal_eval(a), int(y), int(x), b) for a, y, x, b in zip(*[iter(shots[4:])] * 4)]
    t, c, goal, avail = '', 0, None, cols - 4
    for k, y, x, body in shots:
        t, c, goal = press(k, t, c, goal, avail)
        rows = wrap(t, avail); r, col = locate(rows, t, c, avail); top = 0
        if len(rows) > 7: top = max(0, min(r - 3, len(rows) - 7))
        if name == 'scroll':
            sec = body.split('\n'); cur = [l for l in sec if '<反白欄' in l][-1]
            ok = cur[2:].split('   <')[0] == t[rows[r][0]:rows[r][1]] and [l for l in sec if l.startswith('─── ↑')] == ([f'─── ↑ {top} more ' + '─' * (cols - len(f'─── ↑ {top} more '))] if top else [])
        else: ok = (r, col + 2) == (y, x)
        total += 1
        if not ok: bad += 1; print('不同', name, repr(k)[:30], '模型', (r, col + 2), 'CC', (y, x), repr(t[rows[r][0]:rows[r][1]]), 'top', top)
print(f'{total} 次按鍵，{bad} 次不同')
