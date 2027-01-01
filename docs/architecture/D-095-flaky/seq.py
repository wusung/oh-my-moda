import sys,re
o=[]
for l in open(sys.argv[1]):
    if 'starting new connection' in l: o.append('C')
    elif 'registering event source' in l and l.rstrip().endswith('interests=READABLE'): o.append('r')
s=''.join(o); print(len(re.findall('C',s)), s.replace('rrr','S '))
