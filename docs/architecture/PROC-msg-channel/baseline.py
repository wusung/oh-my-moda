# 每日：herdr agent prompt 次數、帶 --wait 次數、timeout／blocked／stalled（只計 agent 的 Bash 呼叫，不含腳本）
import json,glob,re,collections,os,time
from datetime import datetime,timedelta
from multiprocessing import Pool
def scan(f):
  c={};n=collections.Counter()
  for l in open(f,errors='replace'):
    if 'herdr agent prompt' not in l and 'tool_result' not in l: continue
    try:o=json.loads(l)
    except: continue
    m=o.get('message');b_=m.get('content') if isinstance(m,dict) else None
    if not isinstance(b_,list) or not o.get('timestamp'): continue
    d=(datetime.fromisoformat(o['timestamp'].replace('Z','+00:00'))+timedelta(hours=8)).strftime('%m-%d')
    for b in b_:
      if not isinstance(b,dict): continue
      cmd=str(b['input'].get('command','')) if b.get('type')=='tool_use' and b.get('name')=='Bash' else ''
      if re.search(r'herdr agent prompt\s+\S',cmd):
        c[b['id']]=d;n[d,'prompt']+=1
        if re.search(r'herdr agent prompt[^;&|\n]*\s--wait\b',cmd): n[d,'wait']+=1
      elif b.get('type')=='tool_result' and b.get('tool_use_id') in c:
        r=json.dumps(b.get('content'),ensure_ascii=False)
        for k in('timeout','agent_blocked','agent_prompt_stalled'):
          if re.search(r'code\\+":\s*\\+"'+k,r): n[c[b['tool_use_id']],k]+=1
  return n
if __name__=='__main__':
  lim=time.time()-9*86400
  fs=[f for f in glob.glob('/home/ubuntu/.claude/projects/-home-ubuntu-Workspace-oh-my-moda*/*.jsonl') if os.path.getmtime(f)>lim]
  with Pool(4) as p: N=sum(p.map(scan,fs,chunksize=4),collections.Counter())
  K=('prompt','wait','timeout','agent_blocked','agent_prompt_stalled');print('day(台北)',*K)
  for i in range(18,27): d='12-%02d'%i;print(d,*[N[d,k] for k in K])
  print('12-19~12-25',*[sum(N['12-%02d'%i,k] for i in range(19,26)) for k in K])
