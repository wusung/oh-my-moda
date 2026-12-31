import re,sys
d=open(sys.argv[1],'rb').read()
for pat,pre,post,n in [(rb"crossSessionInbound[\"']?:",10,450,4),(rb"dialogExpiry[\"']?:",10,450,4),(rb"Always deliver (is|in)",150,250,6),(rb"How long a held",100,300,2),(rb"messages? (per|a) (second|minute)",200,200,3)]:
    seen=set()
    for m in re.finditer(pat,d):
        s=d[max(0,m.start()-pre):m.end()+post]
        if b'\x00' in s or s in seen: continue
        seen.add(s); print('=== ',pat.decode(),s.decode('utf8','replace'))
        if len(seen)>=n: break
