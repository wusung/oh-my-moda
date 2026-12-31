import json,os,sys,subprocess,threading,time
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; RES={}
def opts(*n): return [{'label':x,'description':'d'+x} for x in n]
SINGLE={'questions':[{'question':'Q1 pick?','header':'H1','multiSelect':False,'options':opts('Alpha','Beta')},{'question':'Q2 pick?','header':'H2','multiSelect':False,'options':opts('Gamma','Delta')}]}
MULTI={'questions':[{'question':'QM pick?','header':'HM','multiSelect':True,'options':opts('Alpha','Beta')}]}
MIX={'questions':[{'question':'QM pick?','header':'HM','multiSelect':True,'options':opts('Alpha','Beta')},{'question':'Q2 pick?','header':'H2','multiSelect':False,'options':opts('Gamma','Delta')},{'question':'Q3 pick?','header':'H3','multiSelect':False,'options':opts('Eps','Zeta')}]}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if b.get('tools') and 'count_tokens' not in self.path:
            import re
            s=json.dumps(b['messages']); k=re.search(r'CASE-([a-z0-9]+)',s).group(1)
            tr=[c for m in b['messages'] if isinstance(m['content'],list) for c in m['content'] if c.get('type')=='tool_result']
            if tr: RES[k]=(tr[0].get('is_error',False),tr[0].get('content'))
            else: call=MIX if k.startswith('x') else MULTI if k.startswith('m') else SINGLE
        blk={'type':'tool_use','id':'toolu_1','name':'AskUserQuestion','input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call)} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':'m','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn','stop_sequence':None},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def run(k,acts,user=None,project=None,flag=None,local=None,envx=None):
    d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w+'/.claude')
    if user is not None: json.dump(user,open(h+'/.claude/settings.json','w'))
    if project is not None: json.dump(project,open(w+'/.claude/settings.json','w'))
    if local is not None: json.dump(local,open(w+'/.claude/settings.local.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0',**(envx or {})}
    def tm(*a): return subprocess.run(['tmux','-S',d+'/tm',*a],capture_output=True,text=True).stdout
    def screen(): return [l.strip()[:150] for l in tm('capture-pane','-p').splitlines() if l.strip() and set(l.strip())!={'─'}]
    args=[exe,'--permission-mode','default']+(['--settings',"'"+json.dumps(flag)+"'"] if flag else [])
    tm('new-session','-d','-x','150','-y','40','-c',w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+args)+'; sleep 700')
    time.sleep(8); tm('send-keys','-l','CASE-'+k); time.sleep(1); tm('send-keys','Enter'); time.sleep(3); t0=time.time(); out=[]
    out.append(('t=0',screen()[-14:]))
    for at,what in acts:
        time.sleep(max(0,at-(time.time()-t0)))
        if what=='shot': out.append((f't={at}',screen()[-12:]+[f'結果={json.dumps(RES.get(k),ensure_ascii=False)}']))
        elif what.startswith('hex:'): tm('send-keys','-H',*what[4:].split())
        elif what.startswith('lit:'): tm('send-keys','-l',what[4:]); time.sleep(0.5); out.append((f't={at} 打 {what[4:]}',screen()[-10:]))
        else: tm('send-keys',what); time.sleep(0.5); out.append((f't={at} 按 {what}',screen()[-10:]))
    OUT[k]=out; tm('kill-server')
OUT={}
T={'askUserQuestionTimeout':'60s'}
CASES=json.loads(open('/tmp/cases.json').read())
ts=[threading.Thread(target=run,args=(c['k'],c['acts']),kwargs=c.get('kw',{})) for c in CASES]
for t in ts: t.start(); time.sleep(0.5)
for t in ts: t.join()
for c in CASES:
    print('#####',c['k'],c['label'])
    for a,s in OUT.get(c['k'],[]): print('  ==',a); print('\n'.join('     '+l for l in s))
    print('  最終結果',json.dumps(RES.get(c['k']),ensure_ascii=False),flush=True)
os._exit(0)
