# Levantamento de um repositorio de mod para a loja: release mais nova, sha256 de cada anexo (o GitHub da), lista de arquivos dentro de cada zip
# (le so o indice do zip pela internet, nada e baixado nem aberto) e o README, para ler antes de por no catalogo.
# Uso: python -I levantar.py <pasta para os textos> dono/repo dono/repo#tag ...    -> <pasta>\levantado.json (formato do indices.json) e um .md por repo
import base64, concurrent.futures as cf, io, json, os, subprocess, sys, urllib.request, zipfile
sys.stdout.reconfigure(encoding='utf-8')
pasta = sys.argv[1]; os.makedirs(pasta, exist_ok=True)
def api(p):
    r = subprocess.run(['gh', 'api', p], capture_output=True, timeout=40)
    return json.loads(r.stdout) if r.returncode == 0 else None
class Remoto(io.RawIOBase):
    def __init__(s, url, tam): s.url, s.tam, s.pos, s.ini, s.buf = url, tam, 0, None, b''
    def seekable(s): return True
    def readable(s): return True
    def seek(s, o, w=0): s.pos = o if w == 0 else s.pos + o if w == 1 else s.tam + o; return s.pos
    def tell(s): return s.pos
    def read(s, n=-1):
        n = s.tam - s.pos if n < 0 else min(n, s.tam - s.pos)
        if n <= 0: return b''
        if s.ini is None or not (s.ini <= s.pos and s.pos + n <= s.ini + len(s.buf)):
            a = max(0, min(s.pos, s.tam - 262144)); b = min(s.tam, max(s.pos + n, a + 262144))
            q = urllib.request.Request(s.url, headers={'Range': f'bytes={a}-{b-1}', 'User-Agent': 'mod-store'})
            with urllib.request.urlopen(q, timeout=40) as r:
                if r.status != 206: raise OSError('sem Range')
                s.buf, s.ini = r.read(), a
        d = s.buf[s.pos - s.ini:s.pos - s.ini + n]; s.pos += n; return d
def um(nome):
    repo, _, tag = nome.partition('#')
    g = api('repos/' + repo) or {}
    rel = api(f'repos/{repo}/releases/tags/{tag}' if tag else f'repos/{repo}/releases/latest') or (api(f'repos/{repo}/releases?per_page=1') or [None])[0]
    lido = api(f'repos/{repo}/readme')
    texto = base64.b64decode(lido['content']).decode('utf-8', 'replace') if lido else ''
    open(os.path.join(pasta, repo.replace('/', '__') + '.md'), 'w', encoding='utf-8').write(texto + '\n\n=== RELEASE ===\n' + ((rel or {}).get('body') or ''))
    e = dict(repo=repo, estrelas=g.get('stargazers_count', 0), licenca=((g.get('license') or {}).get('spdx_id') or '').replace('NOASSERTION', ''), versao=(rel or {}).get('tag_name', ''), data=((rel or {}).get('published_at') or '')[:10], confirma={}, usa=[], anexos=[], zips=[])
    for a in (rel or {}).get('assets', []):
        x = dict(nome=a['name'], tam=a['size'], sha=(a.get('digest') or '').replace('sha256:', ''), url=a['browser_download_url']); e['anexos'].append(x)
        if a['name'].lower().endswith('.zip'):
            try:
                with zipfile.ZipFile(Remoto(x["url"], x["tam"])) as z: e['zips'].append(dict(x, arquivos=[n for n in z.namelist() if not n.endswith('/')]))
            except Exception as err: print(repo, a['name'], 'zip nao lido:', err)
    low = texto.lower(); e['usa'] = [u for u in ('vise', 'vicehook') if u in low]
    return e
with cf.ThreadPoolExecutor(10) as ex: R = list(ex.map(um, sys.argv[2:]))
json.dump({r['repo'].lower(): r for r in R}, open(os.path.join(pasta, 'levantado.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
for r in R: print(f"{r['repo']:44} {r['versao']:16} {r['data']} {r['estrelas']:4}* {r['licenca'] or '-':10} {','.join(r['usa'])} | " + '; '.join(f"{a['nome']} {a['tam']/1e6:.1f}MB{'' if a['sha'] else ' SEM SHA'}" for a in r['anexos'])[:300])
