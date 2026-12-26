import json,glob,re,collections
calls={}; res={}; users=[]
for f in glob.glob('/home/ubuntu/.claude/projects/-home-ubuntu-Workspace-oh-my-moda*/*.jsonl'):
  for l in open(f,errors='replace'):
    if not('herdr agent prompt' in l or 'tool_result' in l or '"type":"user"' in l or 'queue-operation' in l or 'queued_command' in l): continue
    try:o=json.loads(l)
    except: continue
    m=o.get('message'); c=m.get('content') if isinstance(m,dict) else None
    ts=o.get('timestamp') or ''
    if isinstance(c,list):
      for b in c:
        if not isinstance(b,dict): continue
        if b.get('type')=='tool_use' and b.get('name')=='Bash' and 'herdr agent prompt' in str(b['input'].get('command','')): calls[b['id']]=(ts,b['input']['command'],f)
        elif b.get('type')=='tool_result' and b.get('tool_use_id') in calls: res[b['tool_use_id']]=json.dumps(b.get('content'),ensure_ascii=False)
        elif b.get('type')=='text' and o.get('type')=='user': users.append((f,ts,b['text']))
    elif isinstance(c,str) and o.get('type')=='user': users.append((f,ts,c))
    if o.get('type')=='queue-operation' and isinstance(o.get('content'),str): users.append((f,ts,o['content']))
    a=o.get('attachment')
    if isinstance(a,dict) and a.get('type')=='queued_command': users.append((f,ts,json.dumps(a.get('prompt'),ensure_ascii=False)))
from datetime import datetime
T=lambda s:datetime.fromisoformat(s.replace('Z','+00:00')).timestamp() if s else 0
users=[(f,T(t),x) for f,t,x in users]
def run(kind,pred):
  n=collections.Counter(); days=collections.Counter()
  for i,r in res.items():
    if not pred(r): continue
    ts,cmd,f=calls[i]; n['total']+=1; days[ts[:10]]+=1
    n['with --wait' if '--wait' in cmd else 'without --wait']+=1
    q=re.search(r'herdr agent prompt\s+\S+\s+(["\'])(.{12,}?)\1',cmd,re.S)
    if not q or '$' in q[2] or '`' in q[2]: n['message not parseable']+=1; continue
    key=q[2][:60]; t=T(ts)
    hit=any(g!=f and -5<=u-t<=1800 and key in x for g,u,x in users)
    n['arrived in another transcript <=30min' if hit else 'not found']+=1
  print(kind,dict(n)); print('  days',sorted(days.items()))
run('TIMEOUT',lambda r:re.search(r'code\\+":\s*\\+"timeout',r))
run('STALLED',lambda r:'agent_prompt_stalled' in r)
run('BLOCKED',lambda r:re.search(r'code\\+":\s*\\+"agent_blocked',r))
run('OK(control)',lambda r:'agent_prompted' in r and 'timeout' not in r)
