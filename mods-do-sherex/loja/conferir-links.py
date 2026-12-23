# Confere se cada arquivo do modstore.json ainda existe no GitHub e se o tamanho bate (so o cabecalho; nada e baixado).
import concurrent.futures as cf, json, sys, urllib.request
sys.stdout.reconfigure(encoding='utf-8')
d = json.load(open(sys.argv[1] if len(sys.argv) > 1 else r'C:\DevNeo4\Sherex-2.7.28-coop\sherex\launcher\src-tauri\src\modstore.json', encoding='utf-8'))
U = {}
def anda(x, dono):
    if isinstance(x, dict):
        dono = x.get('id') or dono
        if isinstance(x.get('url'), str) and x['url'].startswith('http'): U[x['url']] = (dono, x.get('size') or x.get('tam'))
        for v in x.values(): anda(v, dono)
    elif isinstance(x, list):
        for v in x: anda(v, dono)
anda(d, '?')
def ve(it):
    url, (dono, tam) = it
    try:
        with urllib.request.urlopen(urllib.request.Request(url, method='HEAD', headers={'User-Agent': 'mod-store'}), timeout=30) as r: n = int(r.headers.get('Content-Length') or 0)
        return None if not tam or not n or n == tam else f'{dono}: tamanho {n} no GitHub, {tam} no catalogo: {url}'
    except Exception as e: return f'{dono}: {e}: {url}'
with cf.ThreadPoolExecutor(12) as ex: ruins = [x for x in ex.map(ve, U.items()) if x]
print(len(U), 'arquivos conferidos;', len(ruins), 'com problema'); print('\n'.join(ruins))
