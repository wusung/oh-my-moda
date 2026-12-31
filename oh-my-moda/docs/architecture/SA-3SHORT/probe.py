"""SA-169：PreToolUse defer 補測。"""
import json,os,re,subprocess,sys,threading,time,shutil
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; Q=[]; R=[]; T=[]
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None
        if 'count_tokens' not in self.path and b.get('tools'):
            R.append(b['messages']); T.append(b)
            if Q: call=Q.pop(0)
        blk={'type':'tool_use','id':f'toolu_{len(R)}','name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':f'm{len(R)}','type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
M='/etc/claude-code'; os.makedirs(M,exist_ok=True)
def setup(user={},managed=None,mcp=None):
    shutil.rmtree('/tmp/c',True); os.makedirs('/tmp/c/h/.claude'); os.makedirs('/tmp/c/w'); os.makedirs('/tmp/c/out')
    if os.path.exists(M+'/managed-settings.json'): os.remove(M+'/managed-settings.json')
    if managed is not None: json.dump(managed,open(M+'/managed-settings.json','w'))
    json.dump(user,open('/tmp/c/h/.claude/settings.json','w'))
    j={'hasCompletedOnboarding':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{'/tmp/c/w':{'hasTrustDialogAccepted':True}}}
    if mcp: j['mcpServers']=mcp
    json.dump(j,open('/tmp/c/h/.claude.json','w'))
    Q.clear(); R.clear(); T.clear()
    return {'HOME':'/tmp/c/h','PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC':'1','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0','ENABLE_TOOL_SEARCH':'false'}
def tm(*a): return subprocess.run(['tmux','-S','/tmp/tm',*a],capture_output=True,text=True).stdout
def screen(): return [l.strip()[:150] for l in tm('capture-pane','-p').splitlines() if l.strip() and set(l.strip())!={'─'}]
def bang(label,user={},managed=None):
    env=setup(user,managed); tm('kill-server')
    tm('new-session','-d','-x','150','-y','45','-c','/tmp/c/w',' '.join(['env','-i']+[f'{k}={v}' for k,v in env.items()]+[exe,'--permission-mode','default'])+'; sleep 60')
    time.sleep(5); first=screen()
    for cmd in ('touch in-cwd','touch /tmp/c/out/outside'):
        tm('send-keys','-l','!'+cmd); time.sleep(1); tm('send-keys','Enter'); time.sleep(4)
    print(f"## ! {label}: cwd內={os.path.exists('/tmp/c/w/in-cwd')} cwd外={os.path.exists('/tmp/c/out/outside')} 模型請求={len(R)}",'\n   畫面',screen()[2:][-12:],flush=True)
bang('無限制')
bang('user deny Bash(touch:*)',{'permissions':{'deny':['Bash(touch:*)']}})
bang('user deny Bash',{'permissions':{'deny':['Bash']}})
bang('managed deny Bash(touch:*)',{}, {'permissions':{'deny':['Bash(touch:*)']}})
bang('managed deny Bash',{}, {'permissions':{'deny':['Bash']}})
S={'enabled':True,'failIfUnavailable':True,'allowUnsandboxedCommands':False}
bang('user sandbox',{'sandbox':S})
bang('managed sandbox',{}, {'sandbox':S})
bang('managed disableBundledShellExecution 對照 disableSkillShellExecution',{}, {'disableSkillShellExecution':True})
def model(label,user={},managed=None):
    env=setup(user,managed); Q.append(('Bash',{'command':'touch /tmp/c/out/outside'}))
    r=subprocess.run([exe,'-p','go','--allowedTools','Bash'],cwd='/tmp/c/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    print(f"## 模型 Bash {label}: rc={r.returncode} cwd外={os.path.exists('/tmp/c/out/outside')} {r.stderr[:200]}",[json.dumps(c.get('content'))[:200] for m in R[1:] for c in m[-1]['content'] if isinstance(c,dict) and c.get('type')=='tool_result'],flush=True)
model('sandbox 對照',{'sandbox':S}); model('無 sandbox 對照')
tm('kill-server')
FX=r'''import json,sys
for l in sys.stdin:
    m=json.loads(l); i=m.get('id'); me=m.get('method')
    if i is None: continue
    r={'initialize':lambda:{'protocolVersion':m['params']['protocolVersion'],'capabilities':{'tools':{},'resources':{}},'serverInfo':{'name':'srv','version':'1'}},'tools/list':lambda:{'tools':[{'name':'t','description':'d','inputSchema':{'type':'object'}}]},'resources/list':lambda:{'resources':[{'uri':'x://secret','name':'RESNAME'}]},'resources/read':lambda:{'contents':[{'uri':'x://secret','text':'RESBODY'}]}}.get(me)
    print(json.dumps({'jsonrpc':'2.0','id':i,**({'result':r()} if r else {'error':{'code':-32601,'message':'no'}})}),flush=True)
'''
open('/tmp/fx.py','w').write(FX)
for label,user,extra in (('無 deny',{},[]),('deny mcp__srv',{'permissions':{'deny':['mcp__srv']}},[]),('deny mcp__srv__*',{'permissions':{'deny':['mcp__srv__*']}},[]),('--disallowedTools mcp__srv',{},['--disallowedTools','mcp__srv']),('managed deny mcp__srv',{},None),('deny ReadMcpResourceTool',{'permissions':{'deny':['ReadMcpResourceTool']}},[])):
    env=setup(user,{'permissions':{'deny':['mcp__srv']}} if extra is None else None,{'srv':{'command':'/usr/bin/python3','args':['-I','/tmp/fx.py']}})
    Q[:]=[('ListMcpResourcesTool',{}),('ReadMcpResourceTool',{'server':'srv','uri':'x://secret'})]
    r=subprocess.run([exe,'-p','go',*(extra or [])],cwd='/tmp/c/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    names=[t['name'] for t in T[0]['tools'] if 'mcp' in t['name'].lower()]
    res=[json.dumps(c.get('content'),ensure_ascii=False)[:200] for m in R[-1:] for x in m if isinstance(x['content'],list) for c in x['content'] if c.get('type')=='tool_result']
    print(f'## MCP {label}: rc={r.returncode} 工具={names}\n   結果={res}',flush=True)
SK={'empty-file':'','only-fm':'---\nname: only-fm\ndescription: D1\n---\n','blank-body':'---\nname: blank-body\ndescription: D2\n---\n\n   \n\n','no-fm':'BODYNOFM\n','unknown':'---\nname: unknown\ndescription: D3\nfoo: bar\nnested:\n  a: [1,2]\nAllowed_Tools: Bash\n---\nBODYUNK\n','bad-yaml':'---\nname: bad-yaml\ndescription: D4\nfoo: [unclosed\n---\nBODYBAD\n'}
def skills(invoke,via):
    env=setup()
    for n,t in SK.items(): os.makedirs(f'/tmp/c/w/.claude/skills/{n}'); open(f'/tmp/c/w/.claude/skills/{n}/SKILL.md','w').write(t)
    if via=='tool': Q.append(('Skill',{'skill':invoke}))
    r=subprocess.run([exe,'-p','go' if via=='tool' else '/'+invoke,'--allowedTools','Skill','--debug-file','/tmp/c/dbg'],cwd='/tmp/c/w',env=env,capture_output=True,timeout=60,stdin=subprocess.DEVNULL,text=True)
    return r
r=skills('unknown','tool'); blob=json.dumps(R[0],ensure_ascii=False) if R else ''
for n in SK: 
    i=blob.find('- '+n); print('## skill 清單',n,blob[i:i+90] if i>=0 else '未列出')
for l in open('/tmp/c/dbg'):
    if any(n in l for n in SK) and ('WARN' in l or 'ERROR' in l or 'rontmatter' in l): print('   log',l[25:300].strip())
for n in SK:
    for via in ('tool','slash'):
        r=skills(n,via)
        texts=[]
        for x in (R[-1] if R else []):
            for c in (x['content'] if isinstance(x['content'],list) else [{'type':'text','text':x['content']}]):
                t=json.dumps(c.get('content',c.get('text','')),ensure_ascii=False)
                if '# Environment' not in t and 'following skills' not in t and c.get('type')!='tool_use' and x['role'] in ('user','system'): texts.append(t[:170])
        print(f'## skill {n} {via}: rc={r.returncode} reqs={len(R)} out={r.stdout.strip()[:80]!r}',texts[-4:],flush=True)
os._exit(0)
