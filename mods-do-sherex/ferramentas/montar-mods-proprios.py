# Empacota para a loja do launcher os componentes compilados aqui que sairam do pacote (hoje: o co-op).
# Uso: python -I montar-mods-proprios.py [pasta do pacote]   -> publicar\release\mods-1\*.zip e loja-de-mods\coop.json
import hashlib, json, os, sys, time, zipfile
sys.stdout.reconfigure(encoding='utf-8')
aqui = os.path.dirname(os.path.abspath(__file__))
pacote = sys.argv[1] if len(sys.argv) > 1 else r'C:\DevNeo4\Sherex-2.7.28-coop\pacote-teste-145'
saida = os.path.join(aqui, '..', 'publicar', 'release', 'mods-1'); os.makedirs(saida, exist_ok=True)
VERSAO = '2.1.0'; nome = f'sherex-mod-coop-{VERSAO}.zip'; zip_ = os.path.join(saida, nome)
base = os.path.join(pacote, 'coop'); lista = []
for r, _, fs in os.walk(base):
    for f in fs: lista.append(os.path.join(r, f))
assert any(f.endswith('shvi_core.dll') for f in lista) and any('licen' in f.lower() for f in lista), 'pacote sem coop'
with zipfile.ZipFile(zip_, 'w', zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    for f in sorted(lista):
        i = zipfile.ZipInfo('coop/' + os.path.relpath(f, base).replace('\\', '/'), (2026, 12, 20, 0, 0, 0)); i.compress_type = zipfile.ZIP_DEFLATED
        z.writestr(i, open(f, 'rb').read())
b = open(zip_, 'rb').read()
d = dict(nome=nome, versao=VERSAO, data='2026-12-20', tam=len(b), sha=hashlib.sha256(b).hexdigest(), url=f'https://github.com/lyrio4148-code/Sherex-AMD/releases/download/mods-1/{nome}')
json.dump(d, open(os.path.join(aqui, 'loja-de-mods', 'coop.json'), 'w', encoding='utf-8'), indent=1)
print(len(lista), 'arquivos,', d)
