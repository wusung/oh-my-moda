"""比對 CC 擷取畫面與幾種換行規則。用法：python3 -I fit.py out/<tag>.json"""
import json,sys,unicodedata,re
D=json.load(open(sys.argv[1])); P=D['paras']
def w(s): return sum(2 if unicodedata.east_asian_width(c) in 'WF' else 0 if unicodedata.combining(c) else 1 for c in s)
def greedy(s,cols):
    rows=['']
    for word in s.split(' '):
        if not rows[-1]: rows[-1]=word
        elif w(rows[-1])+1+w(word)<=cols: rows[-1]+=' '+word
        else: rows.append(word)
    return rows
def keep_space(s,cols):
    """保留空白的換行（wrap-ansi trim:false）：列剛好填滿時，分隔空白落到下一列開頭並佔一欄。"""
    rows=['']
    for i,word in enumerate(s.split(' ')):
        if i:
            if w(rows[-1])>=cols: rows.append('')
            rows[-1]+=' '
        if w(rows[-1])+w(word)>cols and w(rows[-1])>0: rows.append('')
        rows[-1]+=word
    return rows
MODELS={'greedy':greedy,'keep_space':keep_space}
blocks={}
for key,L in D['screens'].items():
    cols,k,how=key.split('|'); cols=int(cols)
    if L is None: print('NO CAPTURE',key); continue
    text=[l[2:] if (l.startswith('● ') or l.startswith('  ')) else l for l in L]
    if k=='all':
        cur=None
        for l in text:
            m=re.fullmatch(r'\s*\[(\w+)\]\s*',l)
            if m: cur=m.group(1); blocks[(cols,cur,how,'all')]=[]
            elif cur and l.strip(): blocks[(cols,cur,how,'all')].append(l.rstrip())
    else: blocks[(cols,k,how,'single')]=[l.rstrip() for l in text if l.strip()]
for name,f in MODELS.items():
    for off in (2,3,4):
        bad=[key for key,obs in blocks.items() if [x.strip() for x in f(P[key[1]],key[0]-off)]!=[x.strip() for x in obs]]
        print(f'{name:11s} width=cols-{off}: {len(blocks)-len(bad)}/{len(blocks)} match', 'first mismatches: %s'%bad[:4] if bad else '')
lead=[(k,i) for k,o in blocks.items() for i,l in enumerate(o) if l.startswith(' ')]
print('captured rows with a visible leading space:',len(lead), lead[:3])
diff=[k for k in blocks if k[2]=='once' and (k[0],k[1],'chunk',k[3]) in blocks and blocks[k]!=blocks[(k[0],k[1],'chunk',k[3])]]
print('once vs chunk differences:',diff[:5])
o=blocks.get((40,'zh6','once','single'))
for l in o or []: print(repr(l), w(l))
