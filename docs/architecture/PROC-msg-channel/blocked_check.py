# agent_blocked 的訊息後來出現在別的 session：30 分鐘內是否有另一次成功送出相同訊息（重送）
import json,glob,re,collections
from datetime import datetime
from multiprocessing import Pool
T=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp() if s else 0
def scan(f):
  calls={};out=[];us=[]
  for l in open(f,errors='replace'):
    if not('herdr' in l or 'tool_result' in l or '"type":"user"' in l or 'queue-operation' in l or 'queued_command' in l): continue
    try:o=json.loads(l)
    except: continue
    m=o.get('message');c=m.get('content') if isinstance(m,dict) else None;t=T(o.get('timestamp'))
    if isinstance(c,list):
      for b in c:
        if not isinstance(b,dict): continue
        if b.get('type')=='tool_use' and b.get('name')=='Bash' and 'herdr agent prompt' in str(b['input'].get('command','')): calls[b['id']]=(t,b['input']['command'])
        elif b.get('type')=='tool_result' and b.get('tool_use_id') in calls:
          r=json.dumps(b.get('content'),ensure_ascii=False);ct,cmd=calls[b['tool_use_id']]
          out.append((f,ct,cmd,bool(re.search(r'code\\+":\s*\\+"agent_blocked',r)),'agent_prompted' in r))
        elif b.get('type')=='text' and o.get('type')=='user': us.append((f,t,b['text'][:3000]))
    elif isinstance(c,str) and o.get('type')=='user': us.append((f,t,c[:3000]))
    if o.get('type')=='queue-operation' and isinstance(o.get('content'),str): us.append((f,t,o['content'][:3000]))
    a=o.get('attachment')
    if isinstance(a,dict) and a.get('type')=='queued_command': us.append((f,t,json.dumps(a.get('prompt'),ensure_ascii=False)[:3000]))
  return out,us
if __name__=='__main__':
  fs=glob.glob('/home/ubuntu/.claude/projects/-home-ubuntu-Workspace-oh-my-moda*/*.jsonl')
  with Pool(4) as p: R=p.map(scan,fs,chunksize=8)
  C=[x for r in R for x in r[0]];U=[x for r in R for x in r[1]];n=collections.Counter()
  for f,t,cmd,bl,ok in C:
    if not bl: continue
    q=re.search(r'herdr agent prompt\s+(\S+)\s+(["\'])(.{12,}?)\2',cmd,re.S)
    if not q or '$' in q[3] or '`' in q[3]: continue
    k=q[3][:60]
    hits=sorted(u-t for g,u,x in U if g!=f and -5<=u-t<=1800 and k in x)
    if not hits: continue
    re_=sorted(c-t for g,c,m,b,o in C if o and k in m and -1800<=c-t<=1800)
    kind='同一指令內也有成功送出' if ok else '30 分鐘內另有成功送出' if re_ else '沒有找到重送'
    n[kind]+=1; print(kind,q[1],'arrive+%ds'%hits[0],'resend',[int(x) for x in re_[:3]],k[:40].replace('\n',' '))
  print(dict(n))
