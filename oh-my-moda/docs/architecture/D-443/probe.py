"""D-443：詢問游標在 No／中間項按 Shift+Tab。"""
import json,os,sys,subprocess,threading,time,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; RES={}; OUT={}
def calls(tool,d):
    return {'write':('Write',{'file_path':d+'/w/new.txt','content':'x\n'}),'edit':('Edit',{'file_path':d+'/w/f.txt','old_string':'old','new_string':'new'}),
            'read':('Read',{'file_path':d+'/outside/o.txt'}),'fetch':('WebFetch',{'url':'https://example.invalid/x','prompt':'p'}),
            'mcp':('mcp__m__act',{}),'bash':('Bash',{'command':'touch bashran','description':'d'})}[tool]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None; k=self.path.split('/')[1]
        if 'count_tokens' not in self.path and b.get('tools'):
            users=[m for m in b['messages'] if m['role']=='user']; s=json.dumps(users[-1]['content'])
            allu=json.dumps([m['content'] for m in users])
            tool=k.split('-')[0]
            if 'tool_result' in s or 'ZZNOTE' in s:
                RES[k]=[str(c.get('content') or c.get('text'))[:110] for c in (users[-1]['content'] if isinstance(users[-1]['content'],list) else [{'text':users[-1]['content']}])]
            elif 'GOCALL' in s:
                if 'tool_result' not in allu:
                    if tool=='edit' and 'EDITREAD' not in allu: call=calls(tool,'/tmp/c/'+k)
                    else: call=calls(tool,'/tmp/c/'+k)
        blk={'type':'tool_use','id':'toolu_1','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':'m'+str(time.time_ns()),'type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
MCP='''import sys,json
for l in sys.stdin:
    m=json.loads(l)
    if 'id' not in m: continue
    r={'protocolVersion':'2025-06-18','capabilities':{'tools':{}},'serverInfo':{'name':'m','version':'1'}} if m['method']=='initialize' else {'tools':[{'name':'act','description':'a','inputSchema':{'type':'object','properties':{}}}]} if m['method']=='tools/list' else {'content':[{'type':'text','text':'MCPRAN'}]}
    print(json.dumps({'jsonrpc':'2.0','id':m['id'],'result':r}),flush=True)
'''
def run(tool,variant):
    k=tool+'-'+variant; d='/tmp/c/'+k; h=d+'/h'; w=d+'/w'; os.makedirs(h+'/.claude'); os.makedirs(w); os.makedirs(d+'/outside')
    open(w+'/f.txt','w').write('old\n'); open(d+'/outside/o.txt','w').write('OUTSIDE\n'); open(d+'/mcp.py','w').write(MCP)
    json.dump({'mcpServers':{'m':{'command':'/usr/bin/python3','args':['-I',d+'/mcp.py']}}},open(d+'/mcp.json','w'))
    json.dump({'skipWebFetchPreflight':True},open(h+'/.claude/settings.json','w'))
    json.dump({'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
    env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false'}
    def tm(*a): return subprocess.run(['tmux','-S',d+'/tm',*a],capture_output=True,text=True).stdout
    def screen(): return [l.rstrip()[:130] for l in tm('capture-pane','-p').splitlines() if l.strip() and set(l.strip())-set('─╌▔ ')  and not re.search('▎|▐|▝|notice hidden',l)]
    def options(): return [l.strip() for l in screen() if re.match(r'\s*(❯\s*)?\d\. ',l)]
    def cur(): return next((o for o in options() if o.startswith('❯')),'')
    def key(*a): tm('send-keys',*a); time.sleep(0.8)
    tm('new-session','-d','-x','150','-y','50','-c',w,' '.join(['env','-i']+[f'{a}={b}' for a,b in env.items()]+[exe,'--permission-mode','default','--mcp-config',d+'/mcp.json','--strict-mcp-config'])+'; sleep 100'); time.sleep(9)
    if tool=='edit':
        pass
    key('-l','GOCALL'); key('Enter'); time.sleep(4)
    o=[]; before=options(); o.append('選項='+str(before))
    if not before: OUT[k]=o+['畫面='+str(screen()[-8:])]; tm('kill-server'); return
    target={'yes':1,'mid':2,'no':len(before),'notype':len(before)}[variant]
    for _ in range(target-1): key('Down')
    o.append('按前游標='+cur()); key('BTab'); time.sleep(1)
    s=screen(); o.append('Shift+Tab 後='+str(s[-6:]))
    if options():
        if variant=='notype': key('-l','ZZNOTE')
        key('Enter'); time.sleep(3)
    else: time.sleep(2)
    o.append('頁尾='+str([l.strip()[:80] for l in screen() if 'mode on' in l or 'accept edits on' in l or 'shortcuts' in l][-1:]))
    o.append('還在詢問='+str(bool(options())))
    o.append('送模型='+str(RES.get(k)))
    o.append('new.txt=%s f.txt=%r bashran=%s'%(os.path.exists(w+'/new.txt'),open(w+'/f.txt').read(),os.path.exists(w+'/bashran')))
    OUT[k]=o; tm('kill-server')
tools=sys.argv[2].split(',')
C=[(t,v) for t in tools for v in ('yes','mid','no','notype')]
ts=[threading.Thread(target=run,args=c) for c in C]
for t in ts: t.start(); time.sleep(0.7)
for t in ts: t.join()
for t,v in C: print('#####',t,v); print('\n'.join('   '+x for x in OUT.get(t+'-'+v,['(無)'])))
sys.stdout.flush(); os._exit(0)
