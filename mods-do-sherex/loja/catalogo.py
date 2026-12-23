# Catalogo da loja de mods do launcher, escrito a mao. `montar-loja-de-mods.py` junta com `indices.json` e gera o modstore.json.
# M(repo, nome, categoria, descricao, extras...)
#   zip   = regex do anexo do release (sem ele: o maior .zip; `solto` = anexos soltos)
#   mapa  = [[prefixo dentro do zip, pasta de destino]]   solto = [[nome do anexo, destino]]
#   tecla = o que o mod usa de fabrica      ajuste = [arquivo, secao, chave, valor]: tecla trocada ao instalar (nada de F, nada de numerico)
#   dentro = o .exe do zip que guarda os arquivos (o launcher le de dentro, nunca roda)
#   principal = arquivos que ligam o mod (quando o indice nao tem a lista)
#   comeco = como comecar a usar (linha propria no cartao, antes das teclas)
#   nota  = aviso no cartao   trava = motivo de estar indisponivel   br = em portugues   junto = ids que precisam vir antes   briga = ids incompativeis
#   pagina = o mod nao esta no GitHub: endereco da pagina do autor (gta6-mods.fr ou libertycity.net); o jogador baixa la e instala o .zip. Com versao e data
CATEGORIAS = [
    ['carros', 'Carros e direção'], ['visual', 'Marcas reais e visual'], ['modos', 'Zumbis e modos de jogo'], ['policia', 'Polícia e crime'],
    ['negocios', 'Dinheiro e negócios'], ['casas', 'Casas e garagens'], ['roupas', 'Roupas e aparência'], ['radio', 'Rádio e som'],
    ['interface', 'Mapa e painel'], ['camera', 'Câmera e fotos'], ['vida', 'Bichos e vida'], ['conforto', 'Saves e conforto'], ['ferramentas', 'Ferramentas'],
]
L = []
def M(repo, nome, cat, desc, **x): L.append(dict(repo=repo, nome=nome, cat=cat, desc=desc, **x))
K = 'Menu do Kerosene (RB + seta esquerda), em Addons.'
V97 = 'Precisa do VISE 0.9.5 ou mais novo; o Sherex usa o 0.9.1. Entra quando o VISE for atualizado.'
VH28 = 'Precisa de um ViceHook mais novo que o do Sherex (0.20.0); o novo derruba o jogo na abertura.'

# ---- carros
M('robin00795/gta6-real-car-logos', 'Logos e nomes reais dos carros', 'carros', 'Põe o emblema e o nome da marca de verdade nos carros do jogo.', especial='logos', nota='São 329 MB e o instalador do autor roda no seu PC: leva alguns minutos e usa 3 GB livres. Não muda nenhum arquivo do jogo.')
M('parricidium/s21carloader', 'Carregador de carros novos (s21)', 'carros', 'A base para pôr carros novos no jogo sem trocar arquivo nenhum. Os três carros abaixo precisam dele.', id='s21carloader', especial='s21')
M('parricidium/s21carloader#golfgti', 'VW Golf GTI', 'carros', 'Carro novo de verdade, com a marca real.', id='s21-golfgti', junto=['s21carloader'], mapa=[['mods/', 'mods/']])
M('parricidium/s21carloader#deltas4', 'Lancia Delta S4', 'carros', 'Carro novo de verdade: o monstro do rali dos anos 80.', id='s21-deltas4', junto=['s21carloader'], mapa=[['mods/', 'mods/']])
M('parricidium/s21carloader#205evo2', 'Peugeot 205 T16 Evo 2', 'carros', 'Carro novo de verdade: o 205 do Grupo B.', id='s21-205evo2', junto=['s21carloader'], mapa=[['mods/', 'mods/']])
# do RDTK_ (brasileiro), 22/12: so no gta6-mods.fr e no libertycity.net, sem licenca para a gente hospedar
M('RDTK_/celta', 'Chevrolet Celta 2014', 'carros', 'O Celta rodando em Leonida, no lugar do Declasse Akane.', id='celta', br=1, pagina='https://gta6-mods.fr/en/celta-2014/', versao='1.0', data='2026-12-22', principal=['mods/stream/Celta/akane.zft'], comeco='No menu do Kerosene, crie o carro Akane: é ele que vira o Celta.')
M('RDTK_/saveiro', 'VW Saveiro G4 Surf', 'carros', 'A Saveiro no lugar do Ganado 1970, a picape do Jason no começo do jogo.', id='saveiro', br=1, pagina='https://gta6-mods.fr/en/saveiro/', versao='V8', data='2026-12-22', trava='Ainda não dá para instalar daqui: o instalador do autor é feito para a VODKA e copia a pasta do jogo (pede 73 GB livres).')
M('RDTK_/trailblazer-pmesp', 'Trailblazer da PMESP', 'carros', 'Viatura da PM de São Paulo, prefixo I-11017.', id='trailblazer-pmesp', br=1, pagina='https://gta6-mods.fr/en/trailblazer-pmesp/', versao='1.0', data='2026-12-22', trava='Ainda não dá para instalar daqui: o instalador do autor só funciona na VODKA oficial.')
M('slammodzZ69/corsa-gsi', 'Corsa GSi 16V 1993', 'carros', 'Carro novo de verdade: o Corsa B GSi, com capô, portas e limpador funcionando.', id='corsa-gsi', pagina='https://gta6-mods.fr/en/addon-opel-corsa-b-gsi-16v-1993/', versao='1.0', data='2026-12-23', principal=['mods/corsagsi.dll'], nota='Instale antes o Carregador de carros novos (s21), aqui da loja.')
M('paulohenriquekavasouza/vicenativeels', 'ViceNativeELS', 'carros', 'Giroflex e sirene completos nas viaturas, ambulâncias e bombeiros: padrões de luz, tons de sirene, buzina e painel na tela.', solto=[['ViceNativeELS.asi', 'mods/']], tecla='Na viatura: I, J, K, L, U, O e Y', nota='Usa as mesmas letras do controle do som do Lafy; o som só responde com o cartão dele aberto.')
M('keiranross/lightbar', 'Lightbar', 'carros', 'Giroflex por etapas: um toque só as luzes, outro liga a sirene, outro desliga.', solto=[['lightbar.luau', 'scripts/']], tecla='Botão da sirene; O apaga as luzes')
M('properrrr/vibrant', 'VIbrant', 'carros', 'Luzes de emergência mais fortes, com reflexo na rua e sirenes próprias.', tecla='Ctrl + F7 e Ctrl + F8; no controle, segurar RB + seta')
M('paulohenriquekavasouza/viceredline', 'ViceRedline', 'carros', 'Mira automática nos veículos armados (LAZER, APC e Ridgway).', solto=[['ViceRedline.asi', 'mods/']])
M('paulohenriquekavasouza/viceunbound', 'ViceUnbound', 'carros', 'Tira o teto de altitude e o limite do mapa para aviões.', solto=[['ViceUnbound.asi', 'mods/']], nota='Longe demais do mapa o jogo pode cair com erro da placa de vídeo (aviso do autor).')
M('monolithbi/eq-transmission-control', 'Câmbio manual com embreagem', 'carros', 'Marchas na mão, embreagem e conta-giros ao lado do minimapa.', solto=[['ManualTransmission.asi', 'plugins/'], ['ManualTransmission.ini', 'plugins/']], tecla='[ e ] trocam a marcha, - embreagem, = manual ou automático, 0 painel', ajuste=[['plugins/ManualTransmission.ini', '', 'key_up', '2'], ['plugins/ManualTransmission.ini', '', 'key_down', '1'], ['plugins/ManualTransmission.ini', '', 'key_clutch', '3'], ['plugins/ManualTransmission.ini', '', 'key_toggle', '4'], ['plugins/ManualTransmission.ini', '', 'key_gauge', '5']], teclanova='No carro: 2 sobe, 1 desce, 3 embreagem, 4 manual ou automático, 5 painel', briga=['leonida-shiftworks', 'nativetransmission'])
M('carbonatedsnot/leonida-shiftworks', 'Leonida ShiftWorks', 'carros', 'Câmbio manual realista, com placa de marcha desenhada na tela.', solto=[['ShiftWorks.asi', 'mods/']], tecla='M liga o modo manual; o menu dele usa F6 e F8', briga=['eq-transmission-control', 'nativetransmission'])
M('0xauro/nativetransmission', 'Native Transmission', 'carros', 'Câmbio manual com ré e freio de verdade.', trava=V97, briga=['eq-transmission-control', 'leonida-shiftworks'])
M('gorys4121/larp-ffb-mod', 'Volante com força (WheelFFB)', 'carros', 'Volante, pedais, câmbio em H e força no volante, com menu em português.', tecla='F8 abre o menu', nota='Só para quem tem volante. O F8 também é do TrueKeys.', briga=['gta6-wheel'])
M('kipavy/gta6-wheel', 'GTA6 Wheel', 'carros', 'Outro suporte a volante, com marcha em H, embreagem e força.', solto=[['gta6_wheel.dll', 'mods/']], tecla='Home abre os ajustes', nota='Só para quem tem volante. O Home também troca a música no Lafy.', briga=['larp-ffb-mod'])
M('imex6k/flyingcarsgtavi', 'Carros voadores (San Andreas)', 'carros', 'O código dos carros voadores: ligue para o CJ no celular e decole.', tecla='Ligação no celular, ou Ctrl + Shift + U')
M('codeswooten/rocket-powered-motorcycle-glider', 'Moto com asa e foguete', 'carros', 'Asas para planar e um foguete em qualquer moto.', solto=[['rocket-powered-motorcycle-glider.luau', 'scripts/']])
M('shoyo99/heliinvertyaxis', 'Helicóptero com eixo invertido', 'carros', 'Inverte só o sobe e desce do helicóptero.', mapa=[['mods/', 'mods/']])
M('alexr03/x3inferno', 'x3Inferno', 'carros', 'Quedas de avião e helicóptero com explosão e fogo de verdade.')
M('null-pointer-it/vise-street-scene', 'Street Scene (rachas)', 'carros', 'Rachas de rua no mundo aberto: desafie quem está do lado ou chame pelo celular.', tecla='Segurar a buzina ao lado de um carro')
M('utachiwana/gta6-honest-races', 'Corridas justas', 'carros', 'Tira o elástico das corridas: os rivais não ganham turbo e quem lidera não é freado.')
M('admmurph/bikestripper', 'BikeStripper', 'carros', 'Opções de tirar retrovisor e placa nas oficinas de moto.')
M('properrrr/vanity', 'VanIty (placas)', 'carros', 'Escreva a placa do seu carro num editor no estilo Leonida.', tecla='F8', nota='O F8 também é do TrueKeys.')
M('piixell/palmshift', 'Palmshift', 'carros', 'Loja de carros no celular: 155 veículos, favoritos, garagem e entrega.', mapa=[['bin/scripts/', 'scripts/']])
M('affifuddin-hazam/persistent-cars', 'Carros que ficam', 'carros', 'Os carros que você escolher voltam para a sua casa a cada carregamento, com as peças.', tecla='F2', ajuste=[['mods/PersistentCars/PersistentCars.ini', '', 'menu', 'K']], teclanova='K abre o menu')
M('dustinrepo/gtavi-invisible-boatmobile', 'Carro invisível', 'carros', 'Deixa o Feroci do jogador invisível.', solto=[['InvBoatMobile.asi', 'mods/']])
# ---- visual
M('rubidadium/show-me-the-logos', 'Nome dos bairros sempre', 'visual', 'O letreiro de cada bairro aparece toda vez que você entra nele.', mapa=[['', 'plugins/']])
M('keiranross/nofilter', 'NoFilter', 'visual', 'Tira o filtro da tela: a borda escura e o tom amarelo-esverdeado.', solto=[['nofilter.luau', 'scripts/']], tecla='U compara com o filtro do jogo')
M('nilszh/clear-water', 'Água limpa', 'visual', 'Dentro da água você enxerga longe e claro.', tecla='U troca a visão')
M('zbgc/real-south-florida', 'Nomes reais do sul da Flórida', 'visual', 'Bairros, cidades e lugares com o nome real de Miami e região.', trava=V97)
M('zbgc/real-apps-vi', 'Apps reais no celular', 'visual', 'Uber, WhatsApp, Instagram e outros no lugar dos apps do jogo.', trava=V97)
M('zbgc/real-miami-signage', 'Placas reais de Miami', 'visual', 'Letreiros e placas com as marcas de verdade.', trava=V97)
M('wintermeat/overkillvi', 'Overkill', 'visual', 'Explosões e batidas fortes despedaçam as pessoas. Muito sangue.', tecla=K, nota='Só para maiores.')
M('nilszh/scuba-anywhere', 'Mergulho em qualquer lugar', 'visual', 'O equipamento de mergulho do jogo quando você quiser.', tecla='K')
# ---- modos
M('ssyst3mfr/leonida-undead', 'Leonida Undead (zumbis)', 'modos', 'Modo zumbi por ondas: rodadas, loja, caixa misteriosa e poderes. Sozinho ou com até 3 amigos.', mapa=[['LeonidaUndead-v1.4.0/mods/ZombieMode/outils/', None], ['LeonidaUndead-v1.4.0/mods/', 'mods/']], tecla='F4', ajuste=[['mods/ZombieMode.ini', 'keys', 'menu', '48'], ['mods/ZombieMode.ini', 'game', 'real_models', '0']], teclanova='0 abre o menu')
M('buzzacar0/infeccao', 'Leonida Infectada', 'modos', 'Sobrevivência zumbi no mundo aberto.', tecla=K, br=1)
M('buzzacar0/dia-d', 'Dia D', 'modos', 'O desembarque da Normandia na praia de Ocean Beach.', tecla=K, br=1)
M('buzzacar0/loucuras', 'Loucuras', 'modos', 'Cinco modos malucos: OVNI, lança-chamas, C4, abdução e meteoros.', tecla=K, br=1)
M('buzzacar0/remover-mar', 'Remover o mar', 'modos', 'Seca o oceano, alaga a cidade ou manda um tsunami.', tecla=K, br=1, briga=['vi-sealevel'])
M('buzzacar0/icones', 'Homem-Aranha e outros', 'modos', 'Homem-Aranha com teia e física, e outros personagens.', tecla=K, br=1)
M('buzzacar0/lugares-secretos', 'Lugares secretos', 'modos', 'Teleporte para interiores escondidos e objetos raros.', tecla=K, br=1)
M('buzzacar0/abrir-tudo', 'Abrir tudo', 'modos', 'Interiores, portas e armas liberados, com teleporte, em português.', tecla=K, br=1, briga=['open-all-interiors'])
M('avixwinner/open-all-interiors', 'Open All Interiors', 'modos', 'Abre os interiores fechados do mapa.', tecla='Menu do VISE (LB + seta direita)', briga=['abrir-tudo'])
M('ikbrian/vi-sealevel', 'Nível do mar', 'modos', 'Sobe ou desce o mar: alague Leonida ou seque tudo.', solto=[['VI-SeaLevel.dll', 'mods/']], tecla='F8 (troca nos ajustes do mod)', nota='O F8 também é do TrueKeys.', briga=['remover-mar'])
M('kingofkfcjamal/fight-club-gta6', 'Fight Club (simples)', 'modos', 'Clube da luta em versão enxuta.', briga=['fight-club-vi'])
M('eyedeuh/fight-club-vi', 'Fight Club VI', 'modos', 'Três clubes da luta com cartaz por noite, torcida, cinturão e temporadas.', zip=r'beta\.zip$', mapa=[['', 'mods/']], briga=['fight-club-gta6'])
M('kingofkfcjamal/rampages-gta6', 'Rampages', 'modos', 'As matanças clássicas: ache a caveira e bata o relógio em 25 lugares.', tecla='G perto da caveira')
M('kingofkfcjamal/roll-club-gta6', 'Roll Club', 'modos', 'Corridas e brincadeiras de cadeira de rodas.')
M('kingofkfcjamal/tempo-gta6', 'Tempo (câmera lenta)', 'modos', 'Uma pílula que deixa tudo em câmera lenta, com o coração batendo.', tecla='G compra; Tab + H usa')
M('nickstemerdink/zpefm', 'Arma da gravidade', 'modos', 'Puxe, carregue e arremesse carros, pessoas e objetos.', tecla='Pela roda de armas (Tab)')
M('sh1v3r718/everyonehatesyou', 'Todo mundo te odeia', 'modos', 'Um botão e a cidade inteira vem atrás de você.', tecla='F9', nota='O F9 também abre o painel do Sherex.')
M('idannymz/superman-gta6', 'Superman', 'modos', 'Voo, força e olhar de calor.', trava=VH28)
M('bwcon/vice-mission-replay', 'Repetir missões', 'modos', 'Jogue de novo as missões que já fez, do começo ou da parte preferida.', mapa=[['', 'mods/']], tecla='F5', nota='O F5 também abre o menu do VISE. Guarde o save antes.')
M('peva3/enrage-vi', 'enRAGE VI', 'modos', 'Inimigos que guardam rancor, gangues e esconderijos, com app no celular.', nota='Versão alpha: ainda em teste pelo autor.')
M('jayem1427/pool-plus', 'Sinuca+', 'modos', 'Câmera por cima da mesa e bola 9 contra o computador.', tecla='B ou R3 na mesa')
M('haillucifer666/vice-restoration', 'Vice Restoration', 'modos', 'As regras dos GTA clássicos: roubo de carro na hora, oficina que limpa a polícia, garagens e ações.', tecla=K)
M('hexabyss/vice-patch', 'Vice Patch', 'modos', 'Um pacote de consertos e pequenas melhorias não oficiais.', nota='No PortWatch, 2 de 4 pessoas disseram que funciona.')
# ---- policia
M('keiranross/helpme', '190 de verdade (HelpMe)', 'policia', 'Ligue 911 no celular: polícia, bombeiros ou ambulância vêm e resolvem.', mapa=[['', 'scripts/']])
M('keiranross/sorryofficer', 'Blitz de trânsito', 'policia', 'A polícia te para por velocidade e sinal vermelho.', solto=[['sorryofficer.luau', 'scripts/']])
M('mimiasfff/mimis-police-overhall', 'Polícia da Mimi', 'policia', 'Ajusta a polícia, com radares no mapa e painel próprio.', zip='Update', tecla='F7', nota='O F7 também é do Sherex.')
M('dukezaummm/sixlablspd', 'SixLab LSPD (policial em português)', 'policia', 'Vista a farda e patrulhe: chamados no rádio, abordagens, prisões, guincho e perseguição, com vozes em português.', dentro='SixLabLSPD.exe', mapa=[[n, ('plugins/' if n.startswith('VIbrant') else 'mods/') + n] for n in ['Florinida FR.dll', 'FlorinidaHud.renderer', 'Florinida FR.ini', 'Florinida FR-station.ini', 'Florinida FR-streets.ini', 'VIbrantFR.asi']], comeco='Aperte T e escolha Key Lento Police Dept, Entrar em serviço e um prefixo (setas e Enter). Antes disso o mod não faz nada. Depois, T > Ir à delegacia; farda, armas e viatura ficam em T > Serviços policiais > Serviços da delegacia. Para trabalhar, T > Pedir chamado.', tecla='T abre o rádio, ponto abre as ferramentas e o resto no teclado numérico', ajuste=[['mods/Florinida FR.ini', 'Keyboard', k, str(v)] for k, v in [('FieldAction', 85), ('QuickFreeze', 74), ('QuickCuff', 75), ('QuickDrag', 76), ('QuickSeat', 79), ('QuickMDT', 73), ('QuickTackle', 48), ('QuickReady', 188), ('EmergencyAssist', 46), ('QuickRadar', 57), ('QuickStop', 56)]] + [['mods/Florinida FR.ini', s, 'PhoneOpen', '0'] for s in ('Keyboard', 'Controller')], teclanova='T rádio, ponto ferramentas, U ação, I computador, J parar, K algemar, L levar, O pôr na viatura, 0 derrubar, vírgula mão no coldre, segurar Delete socorro. Na viatura: 8 abordagem, 9 radar, F2 luzes', nota='São 79 MB. Mod novo, ainda em teste no Sherex.', br=1, briga=['vibrant', 'lightbar', 'vicenativeels'])
M('laciamemeframe/police-patrol', 'Patrulha policial', 'policia', 'Trabalhe de policial: chamados, prisões, multas e patentes.', tecla='F3', nota='O F3 também é do Sherex.')
M('siemipier/bank-heist-mod', 'Assalto a banco', 'policia', 'Roube os 8 cofres de Leonida com a Lucia: alarme, câmeras e furadeira.', mapa=[['BankHeistMod-1.0.3/bin/plugins/', 'plugins/'], ['BankHeistMod-1.0.3/bin/scripts/', 'scripts/']])
M('s3raph-1m/openvault', 'Cofre aberto', 'policia', 'A porta do cofre do banco fica aberta.')
M('ikbrian/vi-copblips', 'Polícia no radar', 'policia', 'As bolinhas vermelhas e azuis da polícia de volta no minimapa.', solto=[['VI-CopBlips.dll', 'mods/']])
M('noburuboer/gta6-no-honor', 'Sempre profissional', 'policia', 'A ficha criminal de Jason e Lucia nunca cai.', briga=['gta6-honor-editor'])
M('noburuboer/gta6-honor-editor', 'Editor da ficha criminal', 'policia', 'Escolha a ficha de cada um num menu.', tecla='Menu do VISE (LB + seta direita)', briga=['gta6-no-honor'])
M('emichuru/gta6-criminal-profile', 'Ficha criminal no Kerosene', 'policia', 'Muda a ficha pelo menu do Kerosene e mostra uma barra na tela.', mapa=[['vicehook/', 'mods/']], tecla='Segurar seta para baixo mostra a barra')
M('darthpotato/fair-profile', 'Ficha justa', 'policia', 'Bater sem matar e brigar com motoqueiro não suja a ficha.', mapa=[['asi/', 'mods/']])
M('crumblecode/vice-wars', 'Guerra de gangues (ViceWars)', 'policia', 'Tome a cidade quarteirão por quarteirão, com a sua gangue.', tecla='Delete')
M('atatotata/kerosene-addons', 'Guerra entre gangues (Ped War)', 'policia', 'Faz gangues e policiais brigarem entre si.', trava='Precisa de um Kerosene modificado pelo autor; com o do Sherex não funciona.')
M('peron4thewin/sidemissionmarkers', 'Missões secundárias no mapa', 'interface', 'Marca as missões secundárias, com descrição.', trava=VH28)
M('senescento/vi-damagereceivedmodifier', 'Dano recebido', 'ferramentas', 'Aumenta ou diminui o dano que você leva.', trava=VH28)
M('majiclama97531-creator/clerk-shop', 'Comprar no balcão', 'roupas', 'Compre tudo da loja de roupa direto com o vendedor.', trava=V97)
M('0xauro/nativefirstperson', 'Primeira pessoa com FOV', 'camera', 'Botão de primeira pessoa e campo de visão de 70 a 120.', trava=V97)
M('thisfkngletters/native-night-vision', 'Visão noturna', 'visual', 'Visão noturna pelo menu do Kerosene.', trava=VH28)
M('kingofkfcjamal/modesty-gta6', 'Censura para live (Modesty)', 'visual', 'Borra ou põe tarja na nudez do jogo, para quem faz live.', zip='win64', mapa=[['', 'mods/']], tecla='[ troca entre borrado, desligado e tarja; segurar ] cobre a tela toda', nota='[ e ] também trocam a música no Lafy: mude as do Lafy em Mods > Lafy Music > Teclas do Lafy.')
# ---- negocios
M('sylvester404/vicehustling', 'VICEHUSTLING', 'negocios', 'Carreira no tráfico: compre, cozinhe, plante, entregue e compre pontos.', mapa=[['*/bin/plugins/', 'plugins/'], ['*/bin/scripts/', 'scripts/']], id='vicehustling', nota='O progresso vale para todos os saves: os guarda-costas seguem você em qualquer um. O botão Resetar zera.')
M('tyeterry1-ctrl/dirty-money', 'Dirty Money', 'negocios', 'Império do crime: compre negócios, lave dinheiro e fuja da polícia.', mapa=[['DirtyMoney-0.42.0/files/plugins/', 'mods/'], ['DirtyMoney-0.42.0/files/scripts/', 'mods/scripts/'], ['DirtyMoney-0.42.0/files/vise/', 'scripts/']], tecla='E pega dinheiro, L pega da mochila')
M('lolelgta/vice-life', 'Vice Life', 'negocios', 'Compre imóveis e toque negócios.', tecla='H abre e fecha o seu ponto')
M('kingofkfcjamal/methdistribution-gta6', 'Trailer do Journey', 'negocios', 'Venda no trailer, com mercados por região e rivais.', nota='Tema de drogas.')
M('kingofkfcjamal/vehicle-missions-gta6', 'Missões de veículo', 'negocios', 'Vigilante, paramédico, táxi, entrega de comida e ônibus.', tecla='Buzina e depois M')
M('v3ry/taxi-leonida', 'Táxi Leonida', 'negocios', 'Trabalhe de taxista como nos GTA antigos.', mapa=[['', 'scripts/']], tecla='T começa e termina o turno')
M('benzobak83/yandaxi', 'Yandaxi (motorista de app)', 'negocios', 'Corridas por aplicativo no celular, com nota e gorjeta.')
M('lajlacode/vice-sportsbook', 'Casa de apostas', 'negocios', 'App de apostas com o dinheiro do jogo.')
M('neocromicon/bettermoneytransfer', 'Caixa eletrônico melhor', 'negocios', 'Digite o valor exato no caixa.', mapa=[['mods/', 'mods/']])
M('naveeleal/vitamins', 'Juntar as bolsas', 'negocios', 'Junta as bolsas de dinheiro numa só.', mapa=[['VISE/', 'scripts/']])
M('wnonymoux-rgb/leonida-account', 'Conta no banco', 'negocios', 'Guarde quanto dinheiro quiser numa conta, uma para cada um, no caixa do banco.', id='leonida-account', tecla='F no balcão do banco')
M('hemmer-zsy/kerosene-corpse-carry', 'Carregar qualquer corpo', 'policia', 'Devolve a opção de carregar corpos em mais situações.', nota='Só para maiores.')
# ---- casas
M('pictoe/vice-living', 'Vice Living', 'casas', 'Casas, móveis, carros e negócios pelo celular, com 1.800 móveis.', zip=r'^ViceLiving\.zip$', mapa=[['mods/', 'mods/'], ['plugins/', 'plugins/'], ['scripts/', 'scripts/']], principal=['mods/ViceLiving.asi', 'plugins/ViceLivingLink.asi', 'scripts/vice_living_phone.luau'], tecla='Pelo celular; E no mundo', nota='São 213 MB e quase 8 mil arquivos.')
M('pictoe/vice-living', 'Criador de personagem', 'roupas', 'Monte um personagem do zero, do mesmo autor do Vice Living.', id='character-creator', zip=r'^CharacterCreator\.zip$')
M('korpsicle/real-garages-vi', 'Garagens de verdade', 'casas', 'Quatro terrenos para comprar, com vagas, oficina e registro dos veículos.')
M('psd8p9czyk-lang/allgarages99', 'Garagens com 99 vagas', 'casas', 'Todas as garagens passam a caber muito mais carros.', mapa=[['AllGarages99.asi', 'plugins/AllGarages99.asi']], nota='Se tirar o mod com a garagem cheia, os carros a mais podem sumir.')
M('itsoutlawzs/that-rv-life', 'Casa no trailer', 'casas', 'Transforme um trailer em casa: pintura, 400 móveis e cesta de basquete.', mapa=[['That-RV-Life-v0.9.0/mods/', 'mods/']])
M('sjackp/home-sweet-home', 'Casa de Key Lento de volta', 'casas', 'A casa do começo do jogo volta depois do capítulo 1, com cama e baú.', tecla='Automático')
M('sjackp/leonida-motels', 'Motéis de Leonida', 'casas', '13 quartos de motel para alugar.')
M('sjackp/checking-out', 'Motel Starlet de volta', 'casas', 'O Starlet volta a ser casa depois do capítulo 2.')
M('sjackp/brians-boatworks-marina', 'Marina do Brian', 'casas', 'Compre, conserte, personalize e guarde barcos.', nota='Usa o elevador de barcos da marina.')
M('bradl3y21/leonida-registry', 'Aviões e barcos seus', 'casas', 'Dois apps no celular para ter avião e barco registrados.')
M('c1yhax/leonida-rebalance', 'Keys (imóveis e veículos)', 'casas', 'Compre veículos e casas e alugue hangar pelo celular.', zip='Keys', tecla='F3', nota='O F3 também é do Sherex; dá para abrir pelo celular.')
# ---- roupas
M('imex6k/extendedshops', 'ExtendedShops', 'roupas', 'Todos os cabelos, barbas, tatuagens, piercings e maquiagens nas lojas do jogo.', nota='Derrubou o jogo duas vezes no nosso teste junto com o Kerosene. Se for usar, desligue o Kerosene.', briga=['kerosene'])
M('ssyst3mfr/lucia-morph', 'Lucia Morph', 'roupas', 'Mantém o rosto da Lucia e troca roupa e corpo, com prévia em 3D.', tecla='F4', nota='O F4 também abre o Kerosene: os dois menus abrem juntos no teclado.')
M('frosttysbots/vicepeds', 'VicePeds', 'roupas', 'Jogue com qualquer pessoa do jogo ou com personagens criados.', tecla='F3', nota='O F3 também é do Sherex.')
M('sweetbellly/heavy-weight-kerosene', 'Peso pesado', 'roupas', 'O sistema de engordar do jogo vai muito mais longe.', tecla=K)
M('vausito/mirror-styles', 'Espelho de casa completo', 'roupas', 'Cabelos, barbas e maquiagens que você comprou, de graça no espelho de casa.')
M('vausito/more-saved-outfits-and-rename', 'Mais roupas salvas', 'roupas', 'Até 31 conjuntos por personagem, com nome.')
M('vausito/extended-trunk-outfits', 'Mais roupas no porta-malas', 'roupas', 'Guarde de 5 a 200 conjuntos no carro.')
M('vausito/persistent-makeup', 'Maquiagem que fica', 'roupas', 'A maquiagem da Lucia não sai no banho nem dormindo.', briga=['larp-makeup-keeper'])
M('432832189/larp-makeup-keeper', 'Makeup Keeper', 'roupas', 'Outra opção para a maquiagem da Lucia ficar.', solto=[['makeup-keeper.asi', 'plugins/']], briga=['persistent-makeup'])
M('sjackp/glove-compartment', 'Todas as luvas', 'roupas', 'Luvas escondidas e exclusivas da história no guarda-roupa.')
M('sjackp/too-much-baggage', 'Todas as bolsas', 'roupas', '19 bolsas para escolher no guarda-roupa.')
M('amatheusrrrf-wq/individual-accessories', 'Acessórios separados', 'roupas', 'Tire ou ponha chapéu e óculos de um sem mexer no outro.', zip='PT-BR', br=1, nota='Só no controle.')
M('huanyu-qaq/trainingrate', 'Treino mais rápido', 'roupas', 'Força, fôlego e foco sobem mais rápido e não caem.', nota='Vem multiplicado de fábrica; mude no TrainingRate.ini.')
M('sweet-victory/protagonist-swap-mod', 'Trocar de protagonista', 'roupas', 'Jogue a história como a Vicki, a Mandy, a Roxy ou qualquer um do elenco, cada um com as suas roupas.', solto=[['protagonist-swap.dll', 'mods/']], tecla='F5', ajuste=[['mods/protagonist-swap.ini', '', 'menu_key', '0']], teclanova='0 abre o menu; no controle, RB + seta direita', nota='São 798 MB, por causa das vozes. Antes de remover, volte a Lucia e o Jason a serem eles mesmos no menu do mod e salve o jogo.')
M('vausito/hair-control', 'Prender o cabelo', 'roupas', 'Prenda ou solte o cabelo na hora que quiser, e ele fica como você deixou.', mapa=[['Hair-Control/plugins/', 'plugins/']], tecla='A pé: L; ou na roda, em Roupas')
# ---- radio
M('c4k3ss/gta-vi-spotify-radio', 'Spotify na rádio', 'radio', 'O seu Spotify como estação do jogo.', mapa=[['', 'mods/']], tecla='Roda da rádio + B pula a música', nota='O Lafy, que já vem no Sherex, faz o mesmo: use um dos dois.', briga=['lafy', 'youtube-music-radio', 'deezer-radio'])
M('fantastic-dave/gta-vi-youtube-music-radio', 'YouTube Music na rádio', 'radio', 'As suas listas do YouTube Music como estação.', id='youtube-music-radio', mapa=[['', 'mods/']], nota='Briga com o Lafy: use um dos dois.', briga=['lafy', 'gta-vi-spotify-radio', 'deezer-radio'])
M('johan0o0/gta-vi-deezer-radio', 'Deezer na rádio', 'radio', 'O seu Deezer como estação.', id='deezer-radio', mapa=[['', 'mods/']], nota='Briga com o Lafy: use um dos dois.', briga=['lafy', 'gta-vi-spotify-radio', 'youtube-music-radio'])
M('buzzacar0/roda-de-radio', 'Roda de rádio (BR)', 'radio', 'Roda de rádio no estilo do GTA V, em português.', mapa=[['mods/menyooStuff/', None], ['mods/', 'mods/']], tecla='Segurar Z', nota='O Z também é do radar no TrueKeys.', br=1, briga=['gta6-radio-wheel'])
M('qub3d2/gta6-radio-wheel', 'Radio Wheel', 'radio', 'Roda de rádio no estilo do GTA V, com músicas e podcasts.', zip=r'^RadioWheel-v[\d.]+\.zip$', tecla='Segurar Z', ajuste=[['mods/RadioWheel.ini', 'RadioWheel', 'Key', '9']], teclanova='No carro: segurar 9', briga=['roda-de-radio'])
M('nvianin/gta-vi-radio-volume', 'Volume do rádio e do fone', 'radio', 'Muda o volume do rádio sem abrir menu.', tecla='Ctrl + Page Up e Ctrl + Page Down; roda da rádio + Y', briga=['gta6-vise-mods'])
M('loronsodev/gta6-vise-mods', 'Volume na roda da rádio', 'radio', 'Segure a roda da rádio e mude o volume para cima e para baixo.', zip='RadioVolume', id='gta6-vise-mods', briga=['gta-vi-radio-volume'])
M('loronsodev/gta6-vise-mods', 'Seta automática', 'carros', 'A seta do carro segue a rota do GPS.', zip='AutoIndicators', id='auto-indicators')
M('realdegrees/grooveanywhere', 'Dançar em qualquer lugar', 'radio', 'Dance com o fone, com o rádio do carro ou com caixas de som na rua.', solto=[['GrooveAnywhere.asi', 'plugins/']])
M('realdegrees/keepheadphones', 'Fone dentro do carro', 'radio', 'O fone continua no ouvido quando você entra num carro com rádio.', solto=[['KeepHeadphones.asi', 'plugins/']])
M('realdegrees/volumetiers', 'Volume no carro e no fone', 'radio', 'O botão de volume baixo, médio e alto da roda da rádio passa a valer no carro e no fone.', solto=[['VolumeTiers.asi', 'plugins/']], briga=['gta-vi-radio-volume'])
# ---- interface
M('garuspl/gta6-gps-hud', 'Setas do GPS', 'interface', 'Setas da rota no estilo dos jogos novos.', tecla='F7', ajuste=[['plugins/GpsArrows.ini', 'General', 'ToggleKey', 'L']], teclanova='L liga e desliga')
M('alexr03/x3gps', 'x3GPS', 'interface', 'GPS melhor: rota mais curta, sem estrada quando você quer, setas no chão e zoom do minimapa.', mapa=[['', 'mods/']], tecla='Home', ajuste=[['mods/x3gps.ini', 'x3gps', 'open_key', '79']], teclanova='O abre o menu')
M('evaildev/vodka-evail', 'DriveHUD do Evail', 'interface', 'Velocímetro em quatro estilos, rota no painel e setas na rua.', mapa=[['*/files/drivehud.dll', 'mods/drivehud.dll']], tecla='F3', nota='O F3 também é do Sherex.')
M('nvianin/gta-vi-minimap-speedometer', 'Velocímetro no minimapa', 'interface', 'Velocidade com a letra do próprio jogo; no avião vira altímetro.')
M('dimouch-design/leonida-map-tracker', 'Colecionáveis no mapa', 'interface', 'Colecionáveis e progresso no mapa e no minimapa, marcados sozinhos.', mapa=[['*/mods/', 'mods/']], tecla='N, O, C, G e U no mapa')
M('bigfloofster/completionistvi', 'CompletionistVI (100%)', 'interface', 'O que falta para 100%, onde está e a rota.', tecla='F3; no controle, R3 + seta para baixo', nota='O F3 também é do Sherex: use pelo controle.')
M('nilszh/map-reveal', 'Mapa revelado', 'interface', 'Tira a névoa do mapa e mostra os lugares.', tecla='Menu do VISE (LB + seta direita)')
M('bwcon/vice-hud-meters', 'Medidores na tela', 'interface', 'Relação do casal e ficha criminal na tela, com menu para mudar.', mapa=[['', 'mods/']], tecla='F12', ajuste=[['mods/HudMeters/HudMeters.ini', 'HudMeters', 'key', 'I']], teclanova='I abre o menu')
M('nilszh/status-hud', 'Status HUD', 'interface', 'Ficha criminal e relação, com menu para editar e travar.', tecla='F12 (troca em Menu key)')
M('salimlabz/gta-vi-better-vitals', 'Vida no estilo GTA V', 'interface', 'Vida, fôlego e foco com animação e batida do coração.', tecla='Page Up', nota='O Page Up também troca a fonte do Lafy.')
M('neocromicon/keepmyhud', 'Painel sempre visível', 'interface', 'Segura o painel original na tela, item por item.', tecla='Ctrl + F7 e Ctrl + F8', ajuste=[['mods/KeepMyHUD.ini', 'General', 'MenuKey', 'Ctrl+K'], ['mods/KeepMyHUD.ini', 'General', 'ToggleKey', 'Ctrl+L']], teclanova='Ctrl + K abre os ajustes, Ctrl + L liga e desliga')
M('darthpotato/street-names', 'Nome da rua', 'interface', 'Mostra a rua em que você está, como no GTA V.', mapa=[['asi/', 'mods/']])
M('iamdopamine/meritline', 'Conquistas (Meritline)', 'interface', 'Conquistas do jogo aparecendo na tela, em português.', solto=[['Achievements.dll', 'mods/']], tecla='F11', nota='O F11 também é do TrueKeys.', briga=['sumonoir-achievements'])
M('sumo1433/sumonoir-achievements', 'Conquistas (SumoNoir)', 'interface', 'Avisos de conquista, lista e caminho para 100%.', mapa=[['mods/', 'mods/']], briga=['meritline'])
M('c4k3ss/gta-vi-rpc', 'Discord: onde você está', 'interface', 'Mostra no Discord o bairro, a rua e a hora do jogo.', mapa=[['', 'mods/']])
M('parkeriscoo/removestore', 'Sem a loja no menu', 'interface', 'Tira o botão da loja do menu de pausa.', solto=[['RemoveStore.dll', 'mods/']])
M('kindeeer/local-achievements', 'Conquistas, 100% e mapa', 'interface', 'Conquistas na tela, lista do 100% que se marca sozinha e mapa do que falta, em português.', mapa=[['mods/', 'mods/']], tecla='F7', ajuste=[['mods/Local-interactives/local_achievements.txt', '[achievements.ini]', 'key', 'Ctrl+J']], teclanova='Ctrl + J, ou o botão Xbox / PS do controle', nota='As fotos dos lugares (705 MB) não vêm junto: estão na página do autor.', briga=['meritline', 'sumonoir-achievements'])
M('nagatito/bsvi', 'Papel de parede e toque do celular', 'interface', 'As suas fotos, GIFs e músicas no celular do jogo, em português.', solto=[['BetterSettings.dll', 'mods/']], comeco='Ponha as imagens em mods\\BSVI\\Wallpapers e as músicas em mods\\BSVI\\Ringtones; escolha no app BSVI do celular.')
# ---- camera
M('crxhvrd/simplecameravi', 'Câmera livre', 'camera', 'Câmera livre com zoom, rolagem e sequência de quadros.', mapa=[['VISE/', 'plugins/']], tecla='F1; no controle, RB + seta direita', ajuste=[['plugins/SimpleCamera.ini', 'Keys', 'MenuKey', '85']], teclanova='U abre o menu')
M('bwcon/vice-city-fpv', 'Drone FPV', 'camera', 'Drone de corrida de verdade em Vice City, com as provas do jogo.', tecla='F1 e F3', nota='O F3 também é do Sherex.')
M('reqlay/fp-drivecam', 'Câmera viva em primeira pessoa', 'camera', 'A câmera de dentro do carro reage a curva, freada e buraco.', solto=[['fp_drivecam.dll', 'mods/']])
M('etaif725/cinecam', 'CineCam', 'camera', 'Controle total da câmera do carro, com setas 3D do GPS.', mapa=[['CineCam-2.0.0/src/scripts/', 'scripts/']], tecla='F2 e F3', nota='O F3 também é do Sherex.')
M('kzolka/galleryexporter', 'Exportar fotos', 'camera', 'Salva no PC as fotos da galeria do celular do jogo.')
M('rxdey/gameplay-tools-mod', 'Luz no carro e meditação', 'camera', 'Luz de preenchimento no carro, meditação rápida e carro de app pelo mapa.', tecla='Ctrl + 8; T no mapa')
# ---- vida
M('eyedeuh/tamed', 'TAMED (bichos)', 'vida', 'Cachorro, gato ou pantera do seu lado, com ordens na roda de armas.', briga=['petmenu', 'companion-pets-k9', 'companion-pets'])
M('donsmods-gta6/petmenu', 'Menu de bichos', 'vida', 'Quantos bichos quiser, com nome e ordens.', solto=[['PetMenu.asi', 'mods/'], ['PetMenu.ini', 'mods/']], tecla='F4', ajuste=[['mods/PetMenu.ini', 'PetMenu', 'menu_key', 'J']], teclanova='J abre o menu', briga=['tamed', 'companion-pets-k9', 'companion-pets'])
M('alborlin/gta6-companion-pets', 'Cão policial', 'vida', 'Cachorro que derruba suspeito, fareja droga e anda no carro.', id='companion-pets-k9', tecla='F6 e teclado numérico', nota='Só funciona com teclado numérico.', briga=['tamed', 'petmenu', 'companion-pets'])
M('kadiratesdev/gta6-companion-pets', 'Companion Pets', 'vida', 'Cachorro, gato ou jacaré de companhia.', id='companion-pets', mapa=[['', 'mods/']], tecla='F6 e teclado numérico', nota='Só funciona com teclado numérico.', briga=['tamed', 'petmenu', 'companion-pets-k9'])
M('keiranross/ofhorse', 'Cavalos', 'vida', 'Chame um cavalo, monte, trote e galope.', tecla='H chama')
M('koma431/gta6-easyfishing', 'Pesca fácil', 'vida', 'A linha não arrebenta e o peixe não foge.', tecla='F6', ajuste=[['mods/EasyFishing.ini', 'EasyFishing', 'ToggleKey', '0xBE']], teclanova='Ponto (.) liga e desliga')
M('kgierek/dynamic-weather-seasons', 'Clima e estações', 'vida', 'Clima que muda sozinho e estações do ano, com menu em português.', tecla='F12; no controle, segurar RB + seta esquerda')
M('nilszh/make-way', 'Abram caminho', 'vida', 'O trânsito sai da frente quando a sua sirene está ligada.')
M('ssyst3mfr/leonida-voices', 'Conversar com o povo (voz)', 'vida', 'Fale no microfone e as pessoas respondem.', trava='Precisa instalar um programa de voz e uma conta de IA à parte. Não dá para instalar com um clique.')
M('trevaun23/vicenet', 'ViceNet (IA nas pessoas)', 'vida', 'Pessoas que conversam, lembram e reagem.', trava='Precisa instalar um programa de voz e uma conta de IA à parte. Não dá para instalar com um clique.')
M('noburuboer/gta6-no-relationship', 'Casal sempre bem', 'vida', 'Nada que você faça piora a relação do Jason com a Lucia.', zip=r'^NoRelationship-[\d.]+\.zip$', briga=['gta6-relationship-editor'])
M('noburuboer/gta6-relationship-editor', 'Editor da relação do casal', 'vida', 'Escolha num menu como está a relação do Jason com a Lucia.', zip=r'^RelationshipEditor-[\d.]+\.zip$', tecla='Menu do VISE (LB + seta direita)', briga=['gta6-no-relationship'])
# ---- conforto
M('utachiwana/gta6-load-where-saved', 'Carregar onde salvou', 'conforto', 'Salve em qualquer lugar e volte bem ali, com carro, armas, hora e clima.', briga=['saved-spot'])
M('xrunept/saved-spot', 'Volta onde salvou (simples)', 'conforto', 'Põe você no lugar exato do último save.', solto=[['saved_spot.luau', 'scripts/']], briga=['gta6-load-where-saved'])
M('jiggsnephron/rotating-quicksave', 'Save rápido e automático', 'conforto', 'Um save sozinho a cada 5 minutos, com histórico de 5.', zip='win64', mapa=[['quicksave_ring.dll', 'mods/quicksave_ring.dll'], ['quicksave_ring.ini', 'mods/quicksave_ring.ini'], ['quicksave_ring.wav', 'mods/quicksave_ring.wav']], tecla='F6', ajuste=[['mods/quicksave_ring.ini', 'quicksave', 'autosave', 'on']], teclanova='Salva sozinho a cada 5 minutos (a tecla do mod só aceita F: F6)')
M('porlock-br/more-save-slots', 'Mais vagas de save', 'conforto', 'Mais páginas nos menus de salvar e carregar.', br=1)
M('hamzahadu/safeexit', 'Sair com segurança', 'conforto', 'O Alt + F4 abre um menu para salvar antes de sair.', solto=[['SafeExit.dll', 'mods/']], nota='No PortWatch só 1 de 3 pessoas disse que funciona.')
M('wuruoye/gta6-mods', 'NightShift (5 em 1)', 'conforto', 'Guarda os autosaves, marca segredos no mapa, limpa procurado e nocauteia sem matar.', mapa=[['plugins/', 'mods/']], tecla=K)
M('itsreapergirl/pronerestored-vi', 'Deitar no chão', 'conforto', 'Deite e atire deitado.', tecla='Z', ajuste=[['plugins/ProneRestored.ini', 'Keys', 'Prone', '0xBC']], teclanova='A pé: vírgula (,) deita')
M('skyjinxx/runanywhere', 'Correr em qualquer lugar', 'conforto', 'Corra onde o jogo obriga a andar.', tecla='F6', ajuste=[['mods/RunAnywhere.ini', 'RunAnywhere', 'key', '221']], teclanova='] liga e desliga')
M('tv7/deeppockets', 'Bolsos fundos', 'conforto', 'Tudo o que você tem numa tela: armas, roupas, itens e conjuntos.', tecla='N')
M('shuwarida/gun-locker', 'Arsenal em qualquer lugar', 'conforto', 'O armário de armas inteiro à mão, com atalhos.', tecla='B abre; 1 a 0 sacam')
M('rasyiidwho/unannoyance-vi', 'Menos chatice', 'conforto', 'Ajusta dia e noite, testemunhas, recuperação e busca da polícia.', nota='Vem com tudo desligado: ligue no unannoyance.default.ini.')
M('dydrmr/steady-time-vi', 'Relógio constante', 'conforto', 'A hora do jogo anda sempre no mesmo passo.')
M('stuartvoid/dualsense-ps5-compatibility', 'DualSense como no PS5', 'conforto', 'Vibração, alto-falante e luzes do controle do PS5, por cabo ou Bluetooth.', id='dualsense-ps5', solto=[['dualsense-ps5.dll', 'mods/'], ['dualsense-ps5.ini', 'mods/']], nota='Só para quem joga com o controle do PS5.')
# ---- ferramentas
M('buzzacar0/editor-de-mapas', 'Editor de mapas (BR)', 'ferramentas', 'Coloque objetos, veículos e pessoas com câmera livre, em português.', tecla='F1 (troca nos ajustes)', br=1, briga=['imzmapeditor'])
M('theimzguy/imzmapeditor', 'IMZ Map Editor', 'ferramentas', 'O editor de mapas original, em inglês.', tecla='F1 (troca nos ajustes)', briga=['editor-de-mapas'])

# ---- saves por capitulo (isaac-btw/AmericasLauncher, pasta saves/): (pacote, vaga, capitulo, nome, missao N de 91, depois vem, ordem)
PACOTES = {
 'jason-house': ('Chapter 1 - Jason House.zip', 283092, '1b36fc7855f8a4429cc8fbe0da952e5031c3bed8e61a2ad4ad4bfd30aaaf17d7'),
 'ch1': ('Chapter 1 - Missions 1-19.zip', 4921755, 'd1d36618773af9e412388ebb05defb5aad838e79dc9eb01fe3eb69d263bbe6d9'),
 'both': ('Chapter 2 - Can control both characters.zip', 2795356, 'ff47a469754a1d21fc4c8a1dc2daef9d466741f38bef5550bb50130d6eb0d99a'),
 'ch2': ('Chapter 2 - Missions 1-10.zip', 6310554, '27d572e5be2c87516644dd6e501ff48fdc3cbfb70fb2a6045ffa68c169f6cf5a'),
 'ch3s': ('Chapter 3 - Start.zip', 2802074, 'b5a0cd6b0b6f1ab7dc5e31284ba4bb10812c3a3fe109d51bd5b005a05f393580'),
 'ch3': ('Chapter 3 - Missions 1-5.zip', 7054963, '4201a38d1e0b2422fd4631a7622750c0f101de3298aef86cd5d410bc987c09ed'),
 'p70': ('%70 Story.zip', 1528138, '99fac601ab9a3c9beb24e23d5391688f2bd4938e9856b9cb1247464ecc980731'),
 'p100': ('%100 Story.zip', 3670082, '5fa2330dedb66d5d8b688d80cae3367f8ccefce47bc3f048476cde118b4dc842'),
 'modded': ('Modded Starter - Maxed Everything!!!!.zip', 570616, 'b923bb4fd02f6858606c6b2ac9c32ce276469045c4627a072c307d3a4cb06692'),
}
S = [
 ('prisao', 'jason-house', '0015', 1, 'Depois da prisão, com o Jason em casa', 1, 'Vem a seguir: Gone Fishing.'),
 ('gone-fishing', 'ch1', '0002', 1, 'Depois de Gone Fishing', 2, 'Vem a seguir: Gear Up.'),
 ('pipework', 'ch1', '0005', 1, 'Depois de Pipework', 7, ''),
 ('coming-home', 'ch1', '0007', 1, 'Depois de Coming Home', 11, ''),
 ('iate', 'ch1', '0010', 1, 'Antes do iate com o Mattia (Day Release)', 15, 'Vem a seguir: a ida a Vice City e o iate.'),
 ('day-release', 'ch1', '0011', 1, 'Depois do iate (Day Release)', 16, ''),
 ('don-gone', 'ch1', '0012', 1, 'Depois de Don Gone', 18, 'Vem a seguir: Recalibration.'),
 ('hospital', 'ch1', '0013', 1, 'Antes do hospital', 19, 'Vem a seguir, sem pausa: Tourist Trap, Home Sweet Home e o hospital (Discharge Time).'),
 ('cap2-comeco', 'ch2', '0014', 2, 'Começo do capítulo 2', 23, 'Depois de What’s in the Bag?.'),
 ('moses', 'ch2', '0000', 2, 'Depois de Moses', 27, ''),
 ('slam-dunk', 'ch2', '0003', 2, 'Depois de Slam Dunk', 29, 'Meio do capítulo 2.'),
 ('dois', 'both', '0001', 2, 'Com os dois personagens livres', 31, 'Depois de Coffee Break: dá para trocar entre Jason e Lucia.'),
 ('cap2-fim', 'ch2', '0008', 2, 'Fim do capítulo 2', 32, 'Vem a seguir: Checking Out, que fecha o capítulo.'),
 ('cap3-comeco', 'ch3s', '0015', 3, 'Começo do capítulo 3', 34, 'Depois de Welcome to Vice City.'),
 ('dubious', 'ch3', '0010', 3, 'Depois de Dubious Provenance', 37, ''),
 ('mami', 'ch3', '0014', 3, 'Depois de Mami Knows Best', 38, ''),
 ('boobie', 'ch3', '0011', 3, 'Metade do capítulo 3', 44, 'Depois de Boobie Time.'),
 ('cap4', 'p70', '0015', 4, 'Começo do capítulo 4', 62, 'Depois de Company Cars. O autor chama de 70%.'),
 ('final', 'p100', '0015', 5, 'História terminada', 91, 'Mundo livre depois do final (The End of the Road).'),
 ('tudo-no-maximo', 'modded', '0000', 0, 'Começo com tudo no máximo', 2, 'Save modificado: dinheiro, armas e atributos no máximo logo no início.'),
]
SAVES_REPO = 'isaac-btw/AmericasLauncher'
