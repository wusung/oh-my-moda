"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages'])
            if Q: call=Q.pop(0)
            if call and call[0]=='SLEEP': time.sleep(call[1]); call=None
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
FX=r'''import json,sys,time,threading
cfg=json.load(open('/tmp/c/plan.json')); L=threading.Lock(); sent=False
def log(d,m): open('/tmp/c/rpc.log','a').write(d+' '+json.dumps(m)+'\n')
def send(m):
    with L: log('S',m); print(json.dumps(m),flush=True)
caps={'tools':{},'experimental':{'claude/channel':cfg.get('cap',{})}}
def push():
    for delay,params in cfg['push']:
        time.sleep(delay)
        if params=='EXIT':
            import os; os._exit(3)
        send({'jsonrpc':'2.0','method':'notifications/claude/channel','params':params})
for l in sys.stdin:
    m=json.loads(l); log('C',m); me=m.get('method'); i=m.get('id')
    ok=lambda r: send({'jsonrpc':'2.0','id':i,'result':r})
    if i is None: continue
    if me=='initialize': ok({'protocolVersion':m['params']['protocolVersion'],'capabilities':caps,'serverInfo':{'name':'srv','version':'1'}})
    elif me=='tools/list':
        ok({'tools':[]})
        if not sent: sent=True; threading.Thread(target=push,daemon=True).start()
    else: send({'jsonrpc':'2.0','id':i,'error':{'code':-32601,'message':'no'}})
'''
def tm(*a): return subprocess.run(['tmux','-S','/tmp/tm',*a],capture_output=True,text=True).stdout
def screen(): return [l.strip()[:170] for l in tm('capture-pane','-p').splitlines() if l.strip() and set(l.strip())!={'─'}]
def setup(plan):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w'); open('/tmp/c/fx.py','w').write(FX)
    json.dump(plan,open('/tmp/c/plan.json','w'))
    open('/tmp/c/hk.py','w').write("import sys,json;j=json.load(sys.stdin);open('/tmp/c/hook','a').write(j['hook_event_name']+' '+json.dumps(j.get('prompt'))[:200]+'\\n')")
    h=[{'hooks':[{'type':'command','command':'/usr/bin/python3 -I /tmp/c/hk.py'}]}]
    json.dump({'hooks':{k:h for k in ('UserPromptSubmit','Stop','Notification','UserPromptExpansion')}},open('/tmp/c/h/.claude/settings.json','w'))
    json.dump({'cachedGrowthBookFeatures':{'tengu_harbor':True},'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'mcpServers':{'srv':{'command':'/usr/bin/python3','args':['-I','/tmp/c/fx.py']}},'projects':{'/tmp/c/w':{'hasTrustDialogAccepted':True}}},open('/tmp/c/h/.claude.json','w'))
    Q.clear(); R.clear()
    return {'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
def brief(c):
    if c.get('type')=='tool_use': return f"tool_use {c['name']}"
    t=c.get('text',c.get('content',''))
    t=t if isinstance(t,str) else json.dumps(t,ensure_ascii=False)
    if '# Environment' in t or t.startswith('<system-reminder>\nAttribution') or 'following skills' in t: return None
    return f"{c.get('type','text')} {json.dumps(t,ensure_ascii=False)[:700]}"
def reqs(only_last=True):
    for n,m in enumerate(R[-1:] if only_last else R):
        print(f'   請求{n if not only_last else len(R)}:')
        for x in m:
            cs=x['content'] if isinstance(x['content'],list) else [{'type':'text','text':x['content']}]
            for c in cs:
                b=brief(c)
                if b: print('     ',x['role'],b)
def hooks():
    if os.path.exists('/tmp/c/hook'): print('   hooks',open('/tmp/c/hook').read().strip().replace('\n',' | ')[:500])
DEV=['--dangerously-load-development-channels','server:srv']
def tui(label,plan,args=DEV,calls=(),typed=None,wait=14,all_=False,extra=()):
    env=setup(plan); Q.extend(calls); tm('kill-server')
    tm('new-session','-d','-x','180','-y','45','-c','/tmp/c/w',' '.join(['env','-i']+[f'{k}={v}' for k,v in env.items()]+[exe,*args,'--permission-mode','default','--allowedTools',"'Bash(sleep *)'",*extra])+'; sleep 60')
    time.sleep(4)
    if any('local development' in l for l in screen()): tm('send-keys','Enter')
    if typed: time.sleep(3); tm('send-keys','-l',typed); time.sleep(0.5); tm('send-keys','Enter')
    time.sleep(wait)
    print(f'## {label} 請求數={len(R)}'); print('   畫面',screen()[3:][-12:]); reqs(not all_); hooks(); sys.stdout.flush()
def pr(label,plan,args=DEV,calls=(),stream=False,hold=10):
    env=setup(plan); Q.extend(calls)
    a=[exe,*(['-p','--input-format','stream-json','--output-format','stream-json','--verbose'] if stream else ['-p','hi']),'--allowedTools','Bash(sleep *)',*args]
    t=time.time(); p=subprocess.Popen(a,cwd='/tmp/c/w',env=env,stdin=subprocess.PIPE if stream else subprocess.DEVNULL,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    if stream:
        p.stdin.write(json.dumps({'type':'user','message':{'role':'user','content':'hi'}})+'\n'); p.stdin.flush(); time.sleep(hold)
    try: o,e=p.communicate(timeout=60)
    except subprocess.TimeoutExpired: p.kill(); o,e=p.communicate()
    print(f'## {label} rc={p.returncode} 秒={time.time()-t:.1f} 請求數={len(R)} stderr={e[:300]!r}')
    if stream: print('   stdout types',[ (j.get('type'),j.get('subtype'),str(j.get('message',{}).get('content',''))[:100] if j.get('type')=='user' else '') for j in map(json.loads,o.splitlines())][:20])
    else: print('   stdout',o[:200])
    reqs(False); hooks(); sys.stdout.flush()
import re,glob
def one(label,push,wait=14,resume=False):
    env=setup({'push':push}); tm('kill-server')
    base=' '.join(['env','-i']+[f'{k}={v}' for k,v in env.items()]+[exe,*DEV,'--debug-file','/tmp/c/dbg'])
    tm('new-session','-d','-x','180','-y','45','-c','/tmp/c/w',base+'; sleep 60'); time.sleep(4); tm('send-keys','Enter'); time.sleep(wait)
    bl=[c.get('text','') for x in (R[-1] if R else []) if x['role']!='assistant' for c in (x['content'] if isinstance(x['content'],list) else [{'text':x['content']}]) if '<channel source' in c.get('text','') and '# Environment' not in c.get('text','')]
    n=sum(t.count('<channel source') for t in bl)
    print('##',label,'請求數',len(R),'最後請求中的事件數',n,'各區塊長度',[len(t) for t in bl][:5],flush=True)
    print('   畫面',screen()[-7:])
    for l in open('/tmp/c/dbg'):
        if re.search(r'(?i)channel notif|Connection error|connection (closed|lost)|transport closed|reconnect|too large|truncat',l): print('   log',l[25:260].strip()); 
    if resume:
        tm('kill-server'); tm('new-session','-d','-x','180','-y','45','-c','/tmp/c/w',base+' --resume; sleep 60'); time.sleep(4); tm('send-keys','Enter'); time.sleep(5); print('   resume 清單',screen()[-7:])
        for f in glob.glob('/tmp/c/h/.claude/projects/*/*.jsonl'):
            for l in open(f):
                j=json.loads(l)
                if j.get('type') in ('user','last-prompt','ai-title','summary','queue-operation'): print('   存檔',l.strip()[:420])
        tm('send-keys','Enter'); time.sleep(6); print('   resume 後畫面',screen()[-9:]); tm('send-keys','Escape'); tm('send-keys','Escape'); time.sleep(2); print('   rewind',screen()[-8:])
    sys.stdout.flush()
one('壞通知後接正常通知',[[5,{'content':5}],[2,{'content':'GOOD'}]])
one('閒置連發 30 則',[[6,{'content':'E0'}]]+[[0,{'content':f'E{i}'}] for i in range(1,30)],wait=20)
one('單則 200KB',[[5,{'content':'x'*200_000}]])
one('單則 2MB',[[5,{'content':'x'*2_000_000}]],wait=20)
one('server 中途結束',[[5,{'content':'EV'}],[2,'EXIT']],wait=18)
one('只有事件的會話',[[5,{'content':'ONLYEVENT'}]],resume=True)
tm('kill-server'); os._exit(0)
