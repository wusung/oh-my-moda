"""SA-445：外掛安裝提示對話框。假官方市集、全離線。"""
import json,os,sys,subprocess,threading,time,re
from http.server import BaseHTTPRequestHandler,ThreadingHTTPServer
exe=sys.argv[1]; CMD={}; OUT={}; N={}
class S(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.end_headers()
    def do_POST(self):
        b=json.loads(self.rfile.read(int(self.headers['content-length']))); call=None; k=self.path.split('/')[1]
        if 'count_tokens' not in self.path and b.get('tools'):
            users=[m for m in b['messages'] if m['role']=='user']; last=users[-1]['content']; s=json.dumps(last)
            m=re.findall(r'GO(\d)',s)
            if m and 'tool_result' not in s: call=('Bash',CMD[k][int(m[-1])])
        blk={'type':'tool_use','id':'toolu_%d'%time.time_ns(),'name':call[0],'input':{}} if call else {'type':'text','text':''}
        d={'type':'input_json_delta','partial_json':json.dumps(call[1])} if call else {'type':'text_delta','text':'ANSWER'}
        ev=[('message_start',{'message':{'id':'m%d'%time.time_ns(),'type':'message','role':'assistant','model':b.get('model'),'content':[],'stop_reason':None,'usage':{'input_tokens':1,'output_tokens':1}}}),('content_block_start',{'index':0,'content_block':blk}),('content_block_delta',{'index':0,'delta':d}),('content_block_stop',{'index':0}),('message_delta',{'delta':{'stop_reason':'tool_use' if call else 'end_turn'},'usage':{'output_tokens':1}}),('message_stop',{})]
        x=''.join(f'event: {e}\ndata: {json.dumps(dict(v,type=e))}\n\n' for e,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(x))); self.end_headers(); self.wfile.write(x)
srv=ThreadingHTTPServer(('127.0.0.1',0),S); threading.Thread(target=srv.serve_forever,daemon=True).start()
def hint(n): return f'<claude-code-hint v="1" type="plugin" value="{n}@claude-plugins-official" />'
def bash(*ns,after=0,**kw): return dict({'command':''.join(f"echo '{hint(n)}' >&2; " for n in ns)+(f'sleep {after}; ' if after else '')+'echo done','description':'d'},**kw)
class Sess:
    def __init__(s,k,cmds):
        s.k=k; d=s.d='/tmp/c/'+k; h=s.h=d+'/h'; s.w=d+'/w'; CMD[k]=cmds
        mp=h+'/.claude/plugins/marketplaces/claude-plugins-official'
        os.makedirs(mp+'/.claude-plugin'); os.makedirs(s.w)
        ent=[]
        for n in ('alpha','beta'):
            os.makedirs(f'{mp}/{n}/.claude-plugin'); os.makedirs(f'{mp}/{n}/commands')
            json.dump({'name':n,'version':'1.0.0','description':'DESC-'+n},open(f'{mp}/{n}/.claude-plugin/plugin.json','w'))
            open(f'{mp}/{n}/commands/{n}cmd.md','w').write('---\ndescription: CMD-%s\n---\nhi\n'%n)
            ent.append({'name':n,'source':'./'+n,'description':'DESC-'+n})
        json.dump({'name':'claude-plugins-official','owner':{'name':'Anthropic'},'plugins':ent},open(mp+'/.claude-plugin/marketplace.json','w'))
        json.dump({'claude-plugins-official':{'source':{'source':'github','repo':'anthropics/claude-plugins-official'},'installLocation':mp,'lastUpdated':'2027-01-01T00:00:00.000Z'}},open(h+'/.claude/plugins/known_marketplaces.json','w'))
        json.dump({'permissions':{'allow':['Bash']}},open(h+'/.claude/settings.json','w'))
        json.dump({'hasCompletedOnboarding':True,'officialMarketplaceAutoInstallAttempted':True,'officialMarketplaceAutoInstalled':True,'customApiKeyResponses':{'approved':['sk-ant-fake-000000000000'[-20:]]},'projects':{s.w:{'hasTrustDialogAccepted':True}}},open(h+'/.claude.json','w'))
        s.env={'HOME':h,'PATH':'/usr/bin:/bin','LANG':'C.UTF-8','TERM':'xterm-256color','SHELL':'/usr/bin/bash','ANTHROPIC_BASE_URL':f'http://127.0.0.1:{srv.server_port}/{k}','ANTHROPIC_API_KEY':'sk-ant-fake-000000000000','DISABLE_AUTOUPDATER':'1','CLAUDE_CODE_MAX_RETRIES':'0'}
        s.start()
    def tm(s,*a): return subprocess.run(['tmux','-S',s.d+'/tm',*a],capture_output=True,text=True).stdout
    def start(s):
        s.tm('new-session','-d','-x','150','-y','50','-c',s.w,' '.join(['env','-i']+[f'{a}={b}' for a,b in s.env.items()]+[exe,'--permission-mode','default'])+'; sleep 100'); time.sleep(9)
    def screen(s,n=14): return [l.rstrip()[:130] for l in s.tm('capture-pane','-p').splitlines() if l.strip() and set(l.strip())-set('─╌▔ ') and not re.search('▎|▐|▝|notice hidden',l)][-n:]
    def dialog(s):
        L=s.screen(30); i=next((i for i,l in enumerate(L) if 'Plugin recommendation' in l or 'plugin' in l.lower() and 'recommend' in l.lower()),None)
        return None if i is None else L[i:]
    def send(s,t,wait=4): s.tm('send-keys','-l',t); time.sleep(0.8); s.tm('send-keys','Enter'); time.sleep(wait)
    def state(s):
        j=json.load(open(s.h+'/.claude.json')); return {k:v for k,v in j.items() if 'hint' in k.lower()}
    def installed(s):
        try: return list(json.load(open(s.h+'/.claude/plugins/installed_plugins.json'))['plugins'])
        except Exception: return []
    def kill(s): s.tm('kill-server'); time.sleep(1)
def c_basic():
    s=Sess('basic',{1:bash('alpha',after=6)}); o=[]
    s.send('GO1',2.5); o.append('指令執行中(2.5s) 對話框='+str(s.dialog())); time.sleep(8); o.append('指令結束後 對話框='+str(s.dialog())); o.append('顯示中 state=%s'%s.state())
    s.tm('send-keys','Escape'); time.sleep(2); o.append('Esc 後 對話框=%s state=%s installed=%s'%(s.dialog(),s.state(),s.installed())); s.send('GO1',12); o.append('同會話再觸發 對話框='+str(s.dialog())); s.kill(); s.start(); s.send('GO1',12); o.append('新會話再觸發(Esc 過) 對話框='+str(s.dialog() and s.dialog()[:3])); s.kill(); return o
def c_two():
    s=Sess('two',{1:bash('alpha','beta'),2:bash('beta')}); o=[]
    s.send('GO1',5); d=s.dialog(); o.append('同一輸出兩提示 alpha=%s beta=%s 畫面=%s'%(any('alpha' in l for l in d or []),any('beta' in l for l in d or []),d))
    s.tm('send-keys','Down'); time.sleep(0.5); s.tm('send-keys','Enter'); time.sleep(3); o.append('選第2項(No) state=%s'%s.state()); o.append('No 後立即 對話框='+str(s.dialog() and s.dialog()[:5]))
    s.send('GO2',5); o.append('同會話換另一外掛 對話框='+str(s.dialog() and s.dialog()[:5])); s.kill(); s.start(); s.send('GO2',5); o.append('新會話另一外掛 對話框='+str(s.dialog() and s.dialog()[:5])); s.kill(); return o
def c_install():
    s=Sess('install',{1:bash('alpha')}); o=[]
    s.send('GO1',5); o.append('對話框='+str(s.dialog())); s.tm('send-keys','Enter'); time.sleep(6); o.append('Yes 後畫面='+str(s.screen(8))); o.append('installed=%s state=%s'%(s.installed(),s.state()))
    s.tm('send-keys','-l','/alphacm'); time.sleep(2); o.append('同會話打 /alphacm 補全='+str(s.screen(6))); s.kill(); return o
def c_kill():
    s=Sess('kill',{1:bash('alpha')}); s.send('GO1',5); d=bool(s.dialog()); s.kill(); o=['顯示後未回答即結束：曾顯示=%s state=%s'%(d,s.state())]; s.start(); s.send('GO1',5); o.append('新會話 對話框='+str(bool(s.dialog()))); s.kill(); return o
def c_timeout():
    s=Sess('timeout',{1:bash('alpha')}); s.send('GO1',5); o=['顯示='+str(s.dialog())]; time.sleep(32); o.append('37s 後 對話框=%s state=%s installed=%s'%(bool(s.dialog()),s.state(),s.installed())); s.kill(); return o
def c_bg():
    s=Sess('bg',{1:bash('alpha',run_in_background=True)}); s.send('GO1',8); o=['背景命令 對話框='+str(s.dialog()), 'state=%s'%s.state()]; s.kill(); return o
def c_bang():
    s=Sess('bang',{}); s.tm('send-keys','-l','!'); time.sleep(0.8); s.send("echo '%s' >&2; echo done"%hint('alpha'),6); o=['! 命令 對話框='+str(s.dialog()),'畫面='+str(s.screen(8))]; s.kill(); return o
C=dict(basic=c_basic,two=c_two,install=c_install,kill=c_kill,timeout=c_timeout,bg=c_bg,bang=c_bang)
def go(k):
    try: OUT[k]=C[k]()
    except Exception as e: OUT[k]=['ERR %r'%e]
ts=[threading.Thread(target=go,args=(k,)) for k in C]
for t in ts: t.start(); time.sleep(0.5)
for t in ts: t.join()
for k in C: print('#####',k); print('\n'.join('   '+str(x) for x in OUT.get(k,['(無)'])))
sys.stdout.flush(); os._exit(0)
