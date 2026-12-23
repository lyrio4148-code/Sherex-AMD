import type { Definition, LaunchOptions, Paths, SettingsTab } from './types'

export interface PathFieldMeta {
  key: keyof Paths
  label: string
  shortLabel: string
  optional?: boolean
  advanced?: boolean
  ext?: string
  help: string
}

export const pathFields: PathFieldMeta[] = [
  {
    key: 'gameDir',
    label: 'Game Folder',
    shortLabel: 'Game',
    help: 'Folder containing game_scarlett_master.exe',
  },
  {
    key: 'larpExe',
    label: 'VODKA Core (vodka.exe)',
    shortLabel: 'vodka.exe',
    ext: 'exe',
    help: 'Path to vodka.exe',
  },
  {
    key: 'dataDir',
    label: 'Data Directory',
    shortLabel: 'Data',
    help: 'Saves and settings.ini',
  },
  {
    key: 'cacheDir',
    label: 'Shader Cache Directory',
    shortLabel: 'Cache',
    help: 'Compiled shaders and pipeline cache',
  },
  {
    key: 'bindings',
    label: 'Mouse & Keyboard Bindings',
    shortLabel: 'Bindings',
    optional: true,
    ext: 'ini',
    help: 'Optional custom bindings.ini file',
  },
  {
    key: 'shaderReplace',
    label: 'Shader Replacements Folder',
    shortLabel: 'Shaders',
    optional: true,
    advanced: true,
    help: 'Leave blank to use bundled shader-replace/',
  },
]

export type LaunchControlType = 'segmented' | 'select' | 'toggle' | 'integer' | 'decimal' | 'dll'

export interface LaunchFieldMeta {
  key: keyof LaunchOptions
  label: string
  description: string
  control: LaunchControlType
  choices?: [string, string][]
  placeholder?: string
  unit?: string
  min?: number
  max?: number
}

const pairChoices = (...values: string[]): [string, string][] => values.map(v => [v, v])

export const launchFields: LaunchFieldMeta[] = [
  {
    key: 'console',
    label: 'Console Profile',
    description: 'Series S uses less VRAM and hits 60 FPS more easily; Series X uses higher console presets.',
    control: 'segmented',
    choices: [
      ['series-s', 'Series S'],
      ['series-x', 'Series X'],
    ],
  },
  {
    key: 'useMfgUnlocker',
    label: 'Built-in MFG-Unlocker',
    description: 'Automatically unlocks native Streamline DLSS Frame Generation (2×–4×) on GeForce RTX 20/30/40 GPUs.',
    control: 'toggle',
  },
  {
    key: 'perfOverlay',
    label: 'Performance Overlay',
    description: 'Shows frame time, FPS, and VRAM usage on screen (toggle anytime with F9).',
    control: 'toggle',
  },
  {
    key: 'dsTriggers',
    label: 'DualSense Adaptive Triggers',
    description: 'Sends the game\'s own PS5 trigger effects to L2/R2 (gun resistance, the throttle notch in cars), with the PS5 rumble curve and the light bar. USB and Bluetooth; turns on by itself when a DualSense is connected.',
    control: 'toggle',
  },
  {
    key: 'dsTriggerStrength',
    label: 'Trigger Strength',
    description: 'How stiff the adaptive triggers feel.',
    control: 'select',
    choices: [
      ['strong', 'Strong (PS5)'],
      ['medium', 'Medium'],
      ['weak', 'Weak'],
      ['off', 'Off'],
    ],
  },
  {
    key: 'dsLightbar',
    label: 'Light Bar',
    description: 'Dynamic follows the game (police lights flash red and blue, as on PS5).',
    control: 'select',
    choices: [
      ['dynamic', 'Dynamic (game)'],
      ['off', 'Off'],
      ['blue', 'Blue'],
      ['red', 'Red'],
      ['amber', 'Amber'],
      ['magenta', 'Magenta'],
      ['white', 'White'],
    ],
  },
  {
    key: 'dsHaptics',
    label: 'DualSense Haptics (USB)',
    description: 'Plays the game\'s PS5 haptic effects on the controller\'s actuators. USB cable only; the controller speaker stays silent.',
    control: 'toggle',
  },
  {
    key: 'ultrawide',
    label: 'Ultrawide',
    description: 'Loads the bundled VI-Ultrawide mod by outcome: renders at your monitor\'s own resolution (21:9, 32:9) with the HUD and menus fitted to it. Options in ultrawide\\uw-options.ini.',
    control: 'toggle',
  },
  {
    key: 'allowTearing',
    label: 'Allow Tearing (VRR / Low Latency)',
    description: 'Uses DXGI tearing presents for lowest latency and G-SYNC/FreeSync. Turn Off if you see a horizontal tear line on non-VRR or hybrid laptop displays.',
    control: 'toggle',
  },
  {
    key: 'vsync',
    label: 'VSync',
    description: 'Locks presents to your display refresh (sync interval 1) to eliminate screen tearing, including with DLSS Frame Generation when supported by your driver.',
    control: 'toggle',
  },
  {
    key: 'skipIntro',
    label: 'Skip Intro Movies',
    description: 'Jumps straight past startup logos to the title screen.',
    control: 'toggle',
  },
  {
    key: 'weatherFix',
    label: 'Dynamic Weather Fix (Experimental)',
    description: 'Fixes stuck weather locks, seasonal schedule progression, and day-0 forecast wraparound (ported from sov87/larp-weather-fix). Off by default.',
    control: 'toggle',
  },
  {
    key: 'lazyPipelines',
    label: 'Lazy Pipeline Compilation',
    description: 'Prepare compute and previously used graphics pipelines during loading. Unseen graphics can still stutter on first use. Leave off for full preloading.',
    control: 'toggle',
  },
  {
    key: 'subrenderWorkers',
    label: 'Subrender Workers',
    description: 'Command recording threads (valid range: 5–8; runtime clamps outside this range).',
    control: 'select',
    choices: pairChoices('5', '6', '7', '8'),
  },
  {
    key: 'dlssPreset',
    label: 'DLSS Render Preset',
    description: 'Transformer / CNN render preset for DLSS. Layer defaults to Preset K.',
    control: 'select',
    choices: [['default', 'Default (K)'], ...pairChoices('M', 'L', 'K', 'J', 'E', 'D', 'C', 'B', 'A')],
  },
  {
    key: 'dlssInt8',
    label: 'DLSS INT8 Acceleration (RTX 20/30)',
    description: 'Hardware INT8 Tensor Core kernels for DLSS SR & Ray Reconstruction on RTX 20/30 GPUs (dlssg_sm86). Auto accelerates RR (all modes) & SR Performance/Ultra Perf; Preset M/L forces INT8 on all quality modes including Quality. With the MFG Unlocker on, the INT8 package does DLSS frame generation itself and the Unlocker is not loaded (the two crash together).',
    control: 'select',
    choices: [
      ['off', 'Off (Stock FP16)'],
      ['auto-precision', 'Auto · Precision (INT8)'],
      ['auto-performance', 'Auto · Performance (INT8 2:4)'],
      ['m-int8', 'Preset M · Precision (INT8)'],
      ['m-perf', 'Preset M · Performance (INT8 2:4)'],
      ['l-int8', 'Preset L · Precision (INT8)'],
      ['l-perf', 'Preset L · Performance (INT8 2:4)'],
    ],
  },
  {
    key: 'mipBias',
    label: 'Texture Mip Bias',
    description: 'Overrides layer texture mip bias. Negative values make textures sharper.',
    control: 'decimal',
    placeholder: 'Auto',
  },
  {
    key: 'streamBudget',
    label: 'Stream Budget',
    description: 'Caps texture and geometry streaming memory requested by the title.',
    control: 'integer',
    min: 1,
    placeholder: 'Default',
    unit: 'MB',
  },
  {
    key: 'cardBudget',
    label: 'Card VRAM Budget',
    description: 'Caps the VRAM allocation budget used by the compatibility layer.',
    control: 'integer',
    min: 1,
    placeholder: 'Default',
    unit: 'MB',
  },
  {
    key: 'dstorageCacheGb',
    label: 'DirectStorage Cache Cap',
    description: 'Maximum decoded data kept in the DirectStorage disk cache.',
    control: 'integer',
    min: 0,
    placeholder: '256',
    unit: 'GB',
  },
  {
    key: 'mfgUnlocker',
    label: 'Custom MFG-Unlocker DLL',
    description: 'Optional override DLL path. Leave blank to use the built-in verified mfg/MFGUnlocker.dll.',
    control: 'dll',
  },
  {
    key: 'ultimateEdition',
    label: 'Ultimate Edition',
    description: 'Owned add-on entitlement · 9PN4LLBR8RCH',
    control: 'toggle',
  },
  {
    key: 'viceCityPack',
    label: 'Vice City Pack',
    description: 'Owned add-on entitlement · 9PLVSSH8849X',
    control: 'toggle',
  },
  // Sherex AMD
  {
    key: 'keyboardMouse',
    label: 'Teclado e mouse no jogo',
    description: 'Desligado: o controle (Xbox/XInput) fica com o slot do jogador e funciona no jogo, não só no F10. Ligue para jogar no teclado e mouse.',
    control: 'toggle',
  },
  {
    key: 'trueKeys',
    label: 'Teclado nativo (TrueKeys)',
    description: 'Controles de teclado e mouse de verdade (TrueKeys 0.4.4, de FiveNine, GPL-3.0): cada tecla faz a ação do próprio jogo para o que você está fazendo (a pé, carro, avião, barco, menus, mapa, roda de armas, celular), o mouse mexe a câmera do jogo sem atraso e os botões na tela viram teclas. Ligado, o teclado e mouse do motor fica desligado. As teclas ficam em truekeys.ini na pasta do jogo (o arquivo se explica; mudanças valem em até 1 s com o jogo aberto). Só para a versão do jogo que ele suporta; desligar devolve o arquivo original do jogo.',
    control: 'toggle',
  },
  {
    key: 'exclusiveFullscreen',
    label: 'Tela cheia exclusiva (AMD Super Resolution)',
    description: 'A tela passa para a resolução do jogo, como o Radeon Super Resolution (RSR) do Adrenalin precisa: ligue o RSR no Adrenalin e escolha no jogo uma resolução menor que a do monitor, e o driver amplia a imagem. Em tela sem bordas o RSR não aparece. Alt+Enter sai e volta. Em teste: se a tela ficar preta, desligue.',
    control: 'toggle',
  },
  {
    key: 'fillScreen',
    label: 'Preencher a tela',
    description: 'Só muda algo quando a resolução tem outro formato que o monitor (4:3 ou 16:10 num monitor 16:9, por exemplo); no mesmo formato a imagem já cobre a tela inteira. Esticar: cobre o monitor inteiro e a imagem fica um pouco esticada (tela cheia em janela e exclusiva). Bordas pretas: mantém o formato e completa com faixas pretas. Vale na próxima vez que o jogo abrir.',
    control: 'select',
    choices: [
      ['stretch', 'Esticar (sem bordas)'],
      ['bars', 'Bordas pretas'],
    ],
  },
  {
    key: 'rtOff',
    label: 'Luzes Sherex (experimental)',
    description: 'Experimental. Liga a iluminação própria do Sherex no lugar do ray tracing: o motor não monta as estruturas de raios (libera de 600 a 960 MB da placa) e a luz dos interiores, a névoa, os reflexos e a luz rebatida passam a ser feitos pelo Sherex, com uma memória de luz de 150 MB. No jogo, F10, aba Luzes (depois de Controls): 37 ajustes ao vivo de cada parte da luz, gravados no settings.ini; mande o que ficou melhor. F9 mostra a memória de luz. Enquanto estiver ligada, as opções de ray tracing do F10 ficam no mínimo; ao desligar, o ray tracing e as suas configurações de antes voltam. Vale na próxima vez que o jogo abrir.',
    control: 'toggle',
  },
  {
    key: 'prompts',
    label: 'Ícones dos botões',
    description: 'Que símbolos o jogo mostra nas dicas da tela. Automático: segue o último aparelho usado (PlayStation para um DualShock 4 ou DualSense ligado direto, Xbox para controle XInput, teclas para o teclado). PlayStation: sempre os símbolos do PlayStation, para quem usa DualShock pelo DS4Windows ou pelo Steam (aí o controle aparece como de Xbox). Vale na próxima vez que o jogo abrir.',
    control: 'select',
    choices: [
      ['auto', 'Automático'],
      ['playstation', 'PlayStation'],
      ['xbox', 'Xbox'],
      ['keys', 'Teclado'],
    ],
  },
  {
    key: 'psPad',
    label: 'Controle de PlayStation (DualShock 4 / DualSense)',
    description: 'Como o controle de PS4 ou PS5 entra no jogo. Automático: o jogo lê o controle direto e, se o Steam ou o DS4Windows também estiver transformando ele em controle de Xbox, evita a tecla repetida. Direto: só o controle de verdade (use se, com o Steam ou o DS4Windows aberto, os botões ou os gatilhos falham, repetem ou não respondem, como no exercício). Pelo Steam ou DS4Windows: o jogo não lê o controle direto e usa só o de Xbox que eles criam (precisa de um deles aberto; sem gatilhos adaptativos, luz e vibração do PS5). Vale na próxima vez que o jogo abrir.',
    control: 'select',
    choices: [
      ['auto', 'Automático'],
      ['direct', 'Direto (só o controle)'],
      ['remapper', 'Pelo Steam ou DS4Windows'],
    ],
  },
  {
    key: 'lafyMusic',
    label: 'Lafy Music (rádio no carro)',
    description: 'Liga a rádio Lafy Music no carro: toca a sua pasta de músicas, links do YouTube ou o Spotify, com capa e volume na tela. No carro, segure a seta para a esquerda e escolha Lafy Music. Roda no VISE 0.9.1 (que também roda os mods do VISE da aba Mods e o menu dele no F5), que usa o mesmo arquivo do Kerosene; com os dois ligados, o Kerosene passa a ser carregado pelo próprio motor. Sem música na pasta, sem link do YouTube e sem Spotify, a rádio liga em silêncio: escolha a fonte na aba Lafy Music. Créditos: Lafy Music (github.com/dukezaummm/Lafy-Music), baseado no GTA 6 Custom Radio Station de kunaiss e no GTA6-FM de mastersword64; VISE de letilav0 (MIT). Vale na próxima vez que o jogo abrir.',
    control: 'toggle',
  },
  {
    key: 'coop',
    label: 'Co-op local (até 4 jogadores)',
    description: 'Liga o 4PlayersCoop 2.1.0 (vyksav, GPL-3.0), que vem junto com o Sherex AMD: até 4 pessoas no modo história, na mesma tela, cada uma com o próprio controle (o teclado e o mouse contam como um). Não tem tela dividida nem jogo pela internet: para um amigo de longe, use o Parsec ou parecido. No jogo: LB + seta para a esquerda (ou F8) abre o menu do co-op; o atalho do controle se troca no menu (Menu shortcut); o menu é em inglês: P2 → Create P2 e depois Device para escolher o controle do amigo. F6 liga e desliga a câmera que acompanha todo mundo. Só o P1 e o teclado (Esc ou P) pausam. Com o co-op ligado o FOV da primeira pessoa fica o do jogo. O F8 também é usado pelo TrueKeys (registro de depuração): no teclado, prefira o menu pelo controle. P2 a P4 atiram dirigindo (mira LB, tiro RB). Vale na próxima vez que o jogo abrir.',
    control: 'toggle',
  },
  {
    key: 'discordStatus',
    label: 'Mostrar no Discord',
    description: 'Com o jogo aberto, o seu Discord mostra Jogando Grand Theft Auto VI, com a logo.',
    control: 'toggle',
  },
  {
    key: 'keroseneFresh',
    label: 'Kerosene começa limpo a cada abertura',
    description: 'A cada vez que o jogo abre, o Kerosene recomeça do zero: em português e sem lembrar nada da sessão passada (opções ligadas, guarda-costas, roupas, corpo, carros e armas salvos). Assim companheiros e opções não passam de um save para outro. A proteção do personagem fica: se o Jason ou a Lucia ficarem estranhos, use Restaurar personagem (Failsafe) no menu do Kerosene. Desligado, ele volta a guardar tudo de uma abertura para a outra.',
    control: 'toggle',
  },
  {
    key: 'kerosene',
    label: 'Kerosene (menu de mods)',
    description: 'Liga o Kerosene 0.10.1-alpha (MIT, ACDevkit), um menu de mods para o modo história, que vem junto com o Sherex AMD. No jogo: controle RB + seta para a esquerda, ou F4 no teclado. Só funciona offline. Desligado, o launcher tira da pasta do jogo só o que ele mesmo pôs; um Kerosene instalado à mão fica. Vale na próxima vez que o jogo abrir.',
    control: 'toggle',
  },
  {
    key: 'pipelinesDrawnOnly',
    label: 'Economia de VRAM (pipelines)',
    description: 'No menu, o jogo prepara só os pipelines que você já viu em partidas anteriores (e os de compute); os outros são feitos na hora, a partir do cache do driver, quando aparecem pela primeira vez. O código dos pipelines na placa cai de uns 435 MB para uns 160 MB, o que ajuda nas cenas pesadas (hospital) a não estourar a VRAM. Pode dar uma travadinha na primeira vez que algo novo aparece. Vale na próxima vez que o jogo abrir.',
    control: 'toggle',
  },
  {
    key: 'protectTargets',
    label: 'Proteger os alvos de desenho na placa',
    description: 'Quando a VRAM enche, o Windows joga alguma coisa da placa para a memória do PC. Ligado, ele deixa os alvos de desenho (as imagens que o jogo escreve em todo quadro) por último. Sem isso, o jogo pode cair para uns 7 fps nas cenas pesadas e não voltar mais. Vale na próxima vez que o jogo abrir.',
    control: 'toggle',
  },
  {
    key: 'driverPriority',
    label: 'Proteger a memória do driver (AMD)',
    description: 'O driver da AMD não marca a memória que os shaders usam para trabalhar como importante, e quando a VRAM aperta o Windows manda justo ela para a RAM e não traz de volta: o jogo prende em uns 6 fps. Ligado, essa memória fica na placa e saem outras coisas no lugar. Só vale em placas AMD. Vale na próxima vez que o jogo abrir.',
    control: 'toggle',
  },
  {
    key: 'texturesYield',
    label: 'Texturas cedem lugar ao driver',
    description: 'Quando a VRAM enche, o Windows escolhe o que sai da placa. Ligado, as texturas que o jogo carrega andando saem primeiro, e não o código dos shaders do driver, que todo desenho usa. Você pode ver alguma textura mais lenta para chegar com a placa cheia, em vez de o jogo cair para uns 6 fps. Vale na próxima vez que o jogo abrir.',
    control: 'toggle',
  },
  {
    key: 'smallHeaps',
    label: 'Aproveitar melhor a VRAM',
    description: 'Guarda os pedaços pequenos de memória juntos, para eles não segurarem blocos grandes quase vazios na placa (medido numa RX 6600: 372 MB vazios presos). Só age em placas com menos de 10 GB. Vale na próxima vez que o jogo abrir.',
    control: 'toggle',
  },
  {
    key: 'vramSaver',
    label: 'Economia de VRAM (alias pool)',
    description: 'Faz os alvos de desenho do jogo dividirem mais memória da placa (512 MB em vez de ~1,3 GB). Em placas com menos de 10 GB isso já vem ligado sozinho, porque a VRAM não cabe de outro jeito. Nas placas de 10 a 11 GB, só ligue se a VRAM estiver estourando: pode trazer de volta brilhos coloridos e blocos quadrados em vidros, carros, água e no menu de pausa quando a tela muda. Em placas de 12 GB ou mais ela não vale (a placa tem espaço, e ligada ela causava esses brilhos numa RX 9070). Vale na próxima vez que o jogo abrir.',
    control: 'toggle',
  },
  {
    key: 'vramHold',
    label: 'Segurar a VRAM (cutscenes)',
    description: 'Ajuda a placa a não passar do limite de memória, principalmente nas cutscenes, onde o jogo carrega personagens e cenário em detalhe máximo com a cidade ainda carregada. Nas cutscenes: quando a placa chega perto do limite, as texturas distantes da cidade afinam na hora para abrir espaço (a cutscene em si nunca é segurada, senão o jogo pula a cena). Precisa de "Teclado e mouse" ligado para o motor saber quando é cutscene. Ligado (qualquer modo menos Desligado), no jogo também: se a placa ficar acima do limite, o streaming das texturas desce até a metade, para sobrar espaço e o Windows conseguir devolver para a placa o que ele jogou na RAM (a "memória compartilhada"); sobe de novo quando sobra espaço. Automático: cutscenes + segurar no jogo (384 MB antes do limite), em placas de 8 GB ou menos. Cutscenes + segurar no jogo: fora das cutscenes, quando a placa passa do limite, o jogo só carrega algo novo depois de jogar fora o que está longe (textura menos nítida por alguns segundos; pode atrapalhar missões). Bloqueio total no jogo: além disso, fora das cutscenes o streaming nunca passa do "Stream Budget" (mais textura massinha). Quando o jogo para esperando a área carregar, ele sempre solta, para nunca travar. Vale na próxima vez que o jogo abrir.',
    control: 'select',
    choices: [
      ['auto', 'Automático'],
      ['off', 'Desligado'],
      ['scenes', 'Só nas cutscenes (abre espaço)'],
      ['game', 'Cutscenes + segurar no jogo'],
      ['total', 'Bloqueio total no jogo'],
    ],
  },
  {
    key: 'fsrVersion',
    label: 'Versão do FSR',
    description: 'Qual FSR o jogo usa quando o upscaler é o FSR. FSR 4.1.2: o novo, com IA, mais nítido e com menos tremido em movimento; na série RX 6000 roda pelo modelo INT8 (custa um pouco mais da placa que o 3.1). FSR 3.1.6: o anterior, mais leve, menos nítido. Automático: 4.1.2 nas placas da série 6000 e mais novas, 3.1.6 nas de 4 a 6 GB. Vale na próxima vez que o jogo abrir.',
    control: 'select',
    choices: [
      ['auto', 'Automático (4.1.2 em placas de 8 GB ou mais)'],
      ['4', 'FSR 4.1.2'],
      ['3', 'FSR 3.1.6 (mais leve)'],
    ],
  },
  {
    key: 'detailGovernor',
    label: 'Ajuste automático de detalhe',
    description: 'Quando a placa chega perto do limite de memória, baixa sozinho a distância de detalhe dos objetos (0,75, depois 0,5) e, se precisar, as texturas um nível, ANTES de estourar: depois de estourar, o Windows manda parte da memória da placa para a RAM e o fps não volta até fechar o jogo. Nas cutscenes age na hora (detalhe 0,25 e texturas dois níveis abaixo) e volta quando a cena acaba. Também olha o processador: com ele cheio (88% ou mais por uns 10 s), baixa só a distância dos objetos, até 0,5, porque com o processador cheio a textura espera a vez e chega atrasada; a textura não é mexida por isso. Com espaço sobrando na placa e o processador aliviado, devolve um degrau de cada vez. As suas opções do F10 não são mudadas no arquivo; o ajuste vale só enquanto precisa. Automático: ligado em placas de 8 GB ou menos. As cutscenes são reconhecidas com "Teclado e mouse" ligado. Vale na próxima vez que o jogo abrir.',
    control: 'select',
    choices: [
      ['auto', 'Automático'],
      ['on', 'Ligado'],
      ['off', 'Desligado'],
    ],
  },
  {
    key: 'vramHoldMb',
    label: 'Limite da VRAM para segurar',
    description: 'A partir de quanto da placa o "Segurar a VRAM" age (abre espaço nas cutscenes e, se escolhido, segura no jogo). Vazio: perto do limite que o Windows dá ao jogo (numa placa de 8 GB, uns 6.900 MB; nas cutscenes ele já age 512 MB antes). Um valor menor age mais cedo: menos risco de estourar, mais textura menos nítida. Um valor maior que o do Windows não adianta: no limite do Windows ele sempre age. Mínimo 1024. Não faz nada com "Segurar a VRAM" desligado. Vale na próxima vez que o jogo abrir.',
    control: 'integer',
    min: 1024,
    placeholder: 'Automático',
    unit: 'MB',
  },
  {
    key: 'waterFix',
    label: 'Corrigir brilhos na água e no vidro',
    description: 'Em placas com menos de 10 GB: tira as manchas verdes e os brilhos coloridos na água, nos vidros e nos carros, mas usa cerca de 800 MB a mais da placa (o alias pool vai de 512 MB para ~1,3 GB). Em placas de 8 GB a VRAM fica no limite: o jogo baixa sozinho a qualidade das texturas mais distantes para caber, e pode engasgar um pouco mais. Não faz nada com "Economia de VRAM" ligada, nem em placas de 10 GB ou mais (lá a correção já vem ligada). Vale na próxima vez que o jogo abrir.',
    control: 'toggle',
  },
  {
    key: 'antiLag',
    label: 'AMD Anti-Lag 2',
    description: 'Menos atraso entre o controle ou o mouse e a tela: o driver da AMD segura o jogo logo antes de ler a entrada. Fica de lado com geração de quadros. Precisa do Adrenalin 24 ou mais novo.',
    control: 'toggle',
  },
  {
    key: 'deferLists',
    label: 'Listas diferidas (VODKA 0.5.0)',
    description: 'Traduz as listas de comando em threads próprias: é de onde vem o ganho de CPU da 0.5.0. Só roda no processador. Desligue se notar travadas ou quedas.',
    control: 'toggle',
  },
  {
    key: 'asyncCompute',
    label: 'Async compute (experimental na AMD)',
    description: 'Fila de compute assíncrona da VODKA 0.5.0, medida só em NVIDIA. Desligado por padrão na AMD; se ligar e a placa cair (device removed), desligue de novo e reinicie o PC.',
    control: 'toggle',
  },
  {
    key: 'rtHoldFrames',
    label: 'Segurar ray tracing ao entrar no mundo',
    description: 'Quadros sem ray tracing a cada entrada no mundo (as AMD travavam ali). Vazio: automático (60 na RX 6600, 300 nas outras).',
    control: 'integer',
    min: 0,
    placeholder: 'Auto',
    unit: 'quadros',
  },
]

export const settingsTabs: { id: SettingsTab; label: string }[] = [
  { id: 'graphics', label: 'Graphics' },
  { id: 'upscaling', label: 'FPS' },
  { id: 'keybinds', label: 'Controls' },
  { id: 'look', label: 'Appearance' },
  { id: 'game', label: 'Game' },
  { id: 'advanced', label: 'Advanced' },
]

export interface KeybindActionMeta {
  key: string
  label: string
  pad: string
  description: string
}

export interface KeybindGroupMeta {
  title: string
  collapsible?: boolean
  actions: KeybindActionMeta[]
}

export const sprintModeOptions: SegmentedOption[] = [
  { value: 'tap', label: 'Tap A' },
  { value: 'holda', label: 'Hold A' },
  { value: 'click', label: 'Click LS' },
  { value: 'hold', label: 'Hold LS' },
]

export const promptStyleOptions: SegmentedOption[] = [
  { value: 'auto', label: 'Auto (PC)' },
  { value: 'keys', label: 'PC Keys' },
  { value: 'xbox', label: 'Xbox' },
  { value: 'playstation', label: 'PlayStation' },
]

export const autoCenterOptions: SegmentedOption[] = [
  { value: 'auto', label: 'Auto (1.5s)' },
  { value: 'off', label: 'Off' },
  { value: 'on', label: 'Stock' },
]

export const keybindGroups: KeybindGroupMeta[] = [
  {
    title: 'Native PC Actions',
    actions: [
      { key: 'Headlights', label: 'Headlights', pad: 'Native', description: 'Toggles vehicle headlights without ducking (H by default).' },
      { key: 'QuickThrow', label: 'Quick Throw / Detonate', pad: 'Native', description: 'Throws equipped throwable while aiming and detonates explosives (G by default).' },
      { key: 'SwitchShoulder', label: 'Swap Camera Shoulder', pad: 'Native', description: 'Swaps left/right aiming shoulder without jumping (X by default).' },
      { key: 'Dive', label: 'Dive Underwater', pad: 'Native', description: 'Dives underwater while swimming (Ctrl by default).' },
      { key: 'VehicleAim', label: 'Drive-By Aim', pad: 'Native', description: 'Aims from cars and boats without braking or opening the Weapon Wheel (RMB by default).' },
      { key: 'Focus', label: 'Focus / Special Ability', pad: 'LS+RS', description: 'Single-button Focus / Special trigger (CapsLock or Mouse4 by default).' },
    ],
  },
  {
    title: 'Vehicles & Aircraft',
    actions: [
      { key: 'Handbrake', label: 'Handbrake', pad: 'Car A', description: 'Car handbrake while driving; Space stays Jump on foot and boats.' },
      { key: 'AircraftYawLeft', label: 'Aircraft Yaw Left', pad: 'Air X', description: 'Rudder yaw left while flying planes, helicopters, or blimps (Q by default).' },
      { key: 'AircraftYawRight', label: 'Aircraft Yaw Right', pad: 'Air B', description: 'Rudder yaw right while flying planes, helicopters, or blimps (E by default).' },
    ],
  },
  {
    title: 'Movement & Sprint',
    actions: [
      { key: 'MoveUp', label: 'Move Forward / Accelerate', pad: 'LS Up', description: 'Walk, run, or accelerate vehicles forward.' },
      { key: 'MoveDown', label: 'Move Backward / Brake', pad: 'LS Down', description: 'Walk backward or brake/reverse vehicles.' },
      { key: 'MoveLeft', label: 'Move Left / Steer Left', pad: 'LS Left', description: 'Strafe or steer left.' },
      { key: 'MoveRight', label: 'Move Right / Steer Right', pad: 'LS Right', description: 'Strafe or steer right.' },
      { key: 'Sprint', label: 'Auto-Sprint Key (Optional)', pad: 'Sprint', description: 'Optional extra auto-sprint key (Shift already sprints via A on Classic scheme).' },
    ],
  },
  {
    title: 'Combat & Actions',
    actions: [
      { key: 'RT', label: 'Fire / Attack', pad: 'RT', description: 'Primary trigger (shoot on foot, fire in vehicles).' },
      { key: 'LT', label: 'Aim / Brake', pad: 'LT', description: 'Left trigger (aim on foot, cinematic speed down).' },
      { key: 'A', label: 'Run / Sprint / Confirm', pad: 'A', description: 'Hold Shift to run/sprint on Classic scheme; Enter confirms menus.' },
      { key: 'B', label: 'Reload / Cancel / Melee', pad: 'B', description: 'Reload weapon, melee, or go back in menus.' },
      { key: 'X', label: 'Jump / Climb / Boat Jump', pad: 'X', description: 'Jump, climb, boat jump, or Cinematic Auto Drive.' },
      { key: 'Y', label: 'Enter / Exit Vehicle', pad: 'Y', description: 'Enter, hijack, or exit vehicles.' },
      { key: 'LB', label: 'Weapon Wheel', pad: 'LB', description: 'Hold Tab for Weapon Wheel (mouse selects; scroll cycles items).' },
      { key: 'RB', label: 'Cover / Car Fire', pad: 'RB', description: 'Take cover on foot or fire from vehicles.' },
      { key: 'LS', label: 'Crouch / Horn / Gear', pad: 'LS', description: 'Crouch on foot, horn in cars, landing gear in aircraft.' },
      { key: 'RS', label: 'Look Behind', pad: 'RS', description: 'Look behind on foot and in vehicles (C or Middle Click).' },
    ],
  },
  {
    title: 'Menus & D-Pad',
    actions: [
      { key: 'Menu', label: 'Pause Menu', pad: 'Menu', description: 'Opens the game pause menu and map.' },
      { key: 'View', label: 'Change Camera', pad: 'View', description: 'Cycles camera distance and first-person view.' },
      { key: 'DpadUp', label: 'D-Pad Up / Phone', pad: 'D-Up', description: 'Opens phone / navigates up.' },
      { key: 'DpadDown', label: 'D-Pad Down', pad: 'D-Down', description: 'Character wheel / radar zoom.' },
      { key: 'DpadLeft', label: 'D-Pad Left', pad: 'D-Left', description: 'Left contextual action / radio.' },
      { key: 'DpadRight', label: 'Interact / D-Pad Right', pad: 'D-Right', description: 'Context interact, partner menu, and headlights fallback (E or Right).' },
    ],
  },
  {
    title: 'Minigame Right-Stick Controls',
    collapsible: true,
    actions: [
      { key: 'RightStickMouse', label: 'Hold for Mouse Right-Stick', pad: '360° RS', description: 'Hold Alt to steer the 360° Right Stick with mouse during hotwiring, lockpicking, or fishing (auto-activates in detected minigames).' },
      { key: 'LookUp', label: 'Right Stick Up', pad: 'RS Up', description: 'Keyboard Right Stick up fallback (I by default).' },
      { key: 'LookDown', label: 'Right Stick Down', pad: 'RS Down', description: 'Keyboard Right Stick down fallback (K by default).' },
      { key: 'LookLeft', label: 'Right Stick Left', pad: 'RS Left', description: 'Keyboard Right Stick left fallback (J by default).' },
      { key: 'LookRight', label: 'Right Stick Right', pad: 'RS Right', description: 'Keyboard Right Stick right fallback (L by default).' },
    ],
  },
]

export interface FieldGroup {
  en: string
  pt: string
  aboutEn?: string
  aboutPt?: string
  fields: string[]
}

/** Where each option lives: one place only, by what the player is looking for. The other effects of the title (depth of
 *  field, vignettes, dark edges, heat haze) need a shader translator this engine does not have, so they are not shown;
 *  neither is what the engine no longer reads (Anti-Lag, FSR version, hold limit, short loading: 22/12/2026). */
export const settingsGroups: Record<'graphics' | 'upscaling' | 'game' | 'advanced', FieldGroup[]> = {
  graphics: [
    { en: 'Screen', pt: 'Tela', fields: ['console', 'resolution', 'display_mode', 'exclusiveFullscreen', 'fillScreen', 'ultrawide'] },
    { en: 'Picture', pt: 'Imagem', fields: ['texture_detail', 'gamma', 'hdr', 'motion_blur', 'rtOff', 'waterFix'] },
    { en: 'City', pt: 'Cidade', fields: ['draw_scale', 'crowd_density', 'traffic_density'] },
  ],
  upscaling: [
    { en: 'Upscaler', pt: 'Upscaler', fields: ['upscaler', 'upscaler_mode', 'upscaler_sharpening'] },
    { en: 'Frame generation', pt: 'Geração de quadros', fields: ['frame_generation', 'frame_generator'] },
    { en: 'Limit and sync', pt: 'Limite e sincronia', fields: ['frame_rate', 'vsync', 'allowTearing'] },
    { en: 'Meter on the screen', pt: 'Medidor na tela', fields: ['perfOverlay', 'panel_scale'] },
  ],
  game: [{ en: 'In the game', pt: 'No jogo', fields: ['skipIntro', 'discordStatus', 'weatherFix'] }],
  advanced: [
    {
      en: "The card's memory",
      pt: 'Memória da placa',
      aboutEn: 'It already comes with the best setting for your card. It is what keeps the FPS from dropping and staying low.',
      aboutPt: 'Já vem no melhor ajuste para a sua placa. É isto que evita o FPS cair e ficar baixo.',
      fields: ['detailGovernor', 'vramHold', 'driverPriority', 'protectTargets', 'texturesYield', 'smallHeaps', 'pipelinesDrawnOnly', 'vramSaver', 'streamBudget', 'cardBudget'],
    },
    {
      en: 'Processor and loading',
      pt: 'Processador e carregamento',
      aboutEn: 'Change one at a time, and use the arrow to put it back.',
      aboutPt: 'Mude uma de cada vez, e use a seta para voltar.',
      fields: ['deferLists', 'subrenderWorkers', 'asyncCompute', 'dstorageCacheGb'],
    },
    { en: 'Fine picture settings', pt: 'Ajuste fino da imagem', fields: ['rtHoldFrames', 'mipBias', 'scaling_mode', 'taa', 'motion_blur_limit', 'motion_blur_scale'] },
    { en: 'Editions and files', pt: 'Edições e arquivos', fields: ['ultimateEdition', 'viceCityPack', 'shaderReplace'] },
  ],
}

/** Settings of the title that repeat one shown elsewhere: seen only while they hold a value of their own. */
export const repeatedSettings = new Set(['manual_mip_bias', 'async_compute_enabled', 'sync_interval'])

/** Who plays, first on the Controls tab. */
export const controlFields: string[] = ['keyboardMouse', 'trueKeys', 'prompts']
export const playstationFields: string[] = ['psPad', 'dsTriggers', 'dsTriggerStrength', 'dsLightbar', 'dsHaptics']

/** Game & everyday paths tab (launch preference + core user directories). */
export const gameTabPathKeys: (keyof Paths)[] = ['gameDir', 'larpExe', 'dataDir', 'cacheDir', 'bindings']

export interface SegmentedOption {
  value: string
  label: string
  matches?: string[]
  disabled?: boolean
  title?: string
}

export const segmentedTitleControls: Record<string, SegmentedOption[]> = {
  display_mode: [
    { value: 'default', label: 'Borderless', matches: ['default', 'borderless'] },
    { value: 'windowed', label: 'Windowed' },
  ],
  hdr: [
    { value: 'default', label: 'Off', matches: ['default', 'off'] },
    { value: 'on', label: 'On' },
  ],
  frame_rate: [
    { value: 'default', label: 'Auto' },
    { value: '20', label: '20' },
    { value: '30', label: '30' },
    { value: '40', label: '40' },
    { value: '60', label: '60' },
  ],
  upscaler: [
    { value: 'default', label: 'Auto' },
    { value: 'off', label: 'Off' },
    { value: 'dlss', label: 'DLSS' },
    { value: 'fsr', label: 'FSR' },
    { value: 'xess', label: 'XeSS' },
  ],
  ray_reconstruction: [
    { value: 'off', label: 'Off', matches: ['default', 'off'] },
    { value: 'on', label: 'On' },
  ],
  upscaler_sharpener: [
    { value: 'default', label: 'RCAS', matches: ['default', 'rcas'] },
    { value: 'cas', label: 'CAS' },
  ],
  frame_generation: [
    { value: 'default', label: 'Off', matches: ['default', 'off'] },
    { value: '2x', label: '2×' },
    { value: '3x', label: '3×' },
    { value: '4x', label: '4×' },
  ],
  frame_generator: [
    { value: 'default', label: 'Auto' },
    { value: 'dlss', label: 'DLSS' },
    { value: 'fsr', label: 'FSR' },
    { value: 'xess', label: 'XeSS' },
  ],
  reflex: [
    { value: 'default', label: 'Auto' },
    { value: 'off', label: 'Off' },
    { value: 'on', label: 'On' },
    { value: 'boost', label: 'Boost' },
  ],
  texture_detail: [
    { value: 'default', label: 'Full', matches: ['default', 'full'] },
    { value: 'auto', label: 'Auto (by VRAM)' },
    { value: 'max 4096 px', label: 'Max 4096 px' },
    { value: 'max 2048 px', label: 'Max 2048 px' },
    { value: 'max 1024 px', label: 'Max 1024 px' },
    { value: '1 level down', label: '−1 Level' },
    { value: '2 levels down', label: '−2 Levels' },
  ],
  taa: [
    { value: 'default', label: 'Auto' },
    { value: '0', label: 'Off (0)' },
    { value: '1', label: '1' },
    { value: '2', label: '2' },
  ],
  motion_blur: [
    { value: 'default', label: 'Auto' },
    { value: 'off', label: 'Off' },
    { value: 'on', label: 'On' },
  ],
}

export function isBinarySwitchDef(def: Definition): boolean {
  return def.choices.length === 2 && def.choices[0] === 'off' && def.choices[1] === 'on'
}

export function advancedGroup({ key }: Definition): string {
  if (key.includes('shadow') || key.startsWith('rt_') || key === 'bvh_quality') return 'Shadows & Ray Tracing'
  if (
    /(lighting|illumination|transmission|subsurface|volumetrics|lens_flares|timecycle)/.test(key) &&
    !key.startsWith('water_')
  ) {
    return 'Lighting & Global Illumination'
  }
  if (/(water|mirror|reflection|ssro)/.test(key)) return 'Water & Reflections'
  if (key.startsWith('vehicle_') || key.startsWith('ped_')) return 'World, Vehicles & Peds'
  if (/(lod|texture|tex_|mip|cull|imposter)/.test(key) && !key.startsWith('weapon_')) return 'LOD & Streaming'
  return 'World, Vehicles & Peds'
}

export const advancedGroups = [
  'Shadows & Ray Tracing',
  'Lighting & Global Illumination',
  'Water & Reflections',
  'LOD & Streaming',
  'World, Vehicles & Peds',
]

/* Crisp 1.5px stroke monochrome SVG icons (100% inline, CSP 'self' compliant) */
export const icons = {
  mods: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 1.9 13.6 5v6L8 14.1 2.4 11V5L8 1.9Z"/><path d="M2.6 5.1 8 8.1l5.4-3M8 8.1v5.8M5.2 3.5l5.5 3.1"/></svg>`,
  setup: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 1.8 13.2 4v3.6c0 3.1-2.2 5.6-5.2 6.6-3-1-5.2-3.5-5.2-6.6V4L8 1.8Z"/><path d="m5.6 8 1.7 1.7 3.2-3.4"/></svg>`,
  brand: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" aria-hidden="true"><rect x="3" y="3" width="18" height="18" rx="3"/><path d="M7.5 7.5 12 16.5l4.5-9" stroke-linecap="round" stroke-linejoin="round"/></svg>`,
  play: `<svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><path d="M4.2 2.8a.6.6 0 0 1 .9-.52l8.1 4.8a.6.6 0 0 1 0 1.04l-8.1 4.8a.6.6 0 0 1-.9-.52V2.8Z"/></svg>`,
  stop: `<svg viewBox="0 0 16 16" fill="currentColor" aria-hidden="true"><rect x="3.5" y="3.5" width="9" height="9" rx="1.2"/></svg>`,
  shaders: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2.2 13.5 5.4v5.2L8 13.8 2.5 10.6V5.4L8 2.2Z"/><path d="M2.5 5.4 8 8.6l5.5-3.2M8 8.6v5.2"/></svg>`,
  settings: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><path d="M2.5 4.2h11M2.5 8h11M2.5 11.8h11"/><circle cx="5.5" cy="4.2" r="1.5" fill="var(--bg-elevated)"/><circle cx="10.5" cy="8" r="1.5" fill="var(--bg-elevated)"/><circle cx="6.8" cy="11.8" r="1.5" fill="var(--bg-elevated)"/></svg>`,
  runtimes: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2 13.5 5 8 8 2.5 5 8 2Z"/><path d="M2.5 8 8 11l5.5-3"/><path d="M2.5 11 8 14l5.5-3"/></svg>`,
  console: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="2" y="2.5" width="12" height="11" rx="1.8"/><path d="M4.8 6.4 7 8.4l-2.2 2M8.4 10.4h2.8"/></svg>`,
  palette: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" aria-hidden="true"><circle cx="8" cy="8" r="5.8"/><path d="M8 2.2a5.8 5.8 0 0 1 0 11.6V2.2Z" fill="currentColor"/></svg>`,
  search: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><circle cx="7.2" cy="7.2" r="4.5"/><path d="m10.8 10.8 2.8 2.8"/></svg>`,
  revert: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 5.5H10a3.5 3.5 0 1 1 0 7H6.5"/><path d="M6.2 3.2 3.8 5.5l2.4 2.3"/></svg>`,
  folder: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2 4.2A1.2 1.2 0 0 1 3.2 3h3l1.3 1.5h5.3A1.2 1.2 0 0 1 14 5.7v6.1a1.2 1.2 0 0 1-1.2 1.2H3.2A1.2 1.2 0 0 1 2 11.8V4.2Z"/></svg>`,
  copy: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="5.5" y="5.5" width="8" height="8" rx="1.2"/><path d="M10.5 5.5V3.7A1.2 1.2 0 0 0 9.3 2.5H3.7a1.2 1.2 0 0 0-1.2 1.2v5.6a1.2 1.2 0 0 0 1.2 1.2h1.8"/></svg>`,
  check: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m3.5 8.4 3 3 6-6.4"/></svg>`,
  shieldCheck: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2 13 4v4c0 3.1-2.1 5.1-5 6-2.9-.9-5-2.9-5-6V4l5-2Z"/><path d="m5.8 8.1 1.5 1.5 3.1-3.3"/></svg>`,
  chevron: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m4.5 6.2 3.5 3.6 3.5-3.6"/></svg>`,
  close: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" aria-hidden="true"><path d="m4.2 4.2 7.6 7.6M11.8 4.2l-7.6 7.6"/></svg>`,
  spark: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2.2v11.6M2.2 8h11.6M4.2 4.2l7.6 7.6M11.8 4.2l-7.6 7.6"/></svg>`,
  save: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 2.5h8.2L13.5 4.8v8.7H2.5V3a.5.5 0 0 1 .5-.5Z"/><path d="M5 2.5v3.2h5V2.5M5 13.5V9.5h6v4"/></svg>`,
  refresh: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M13 8a5 5 0 1 1-1.3-3.4L13 6"/><path d="M13 2.8V6H9.8"/></svg>`,
  download: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 2.5v7.8M5 7.5 8 10.6l3-3.1M3 13h10"/></svg>`,
  upload: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 10.5V2.7M5 5.6 8 2.5l3 3.1M3 13h10"/></svg>`,
  info: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><circle cx="8" cy="8" r="5.8"/><path d="M8 7.3v3.5"/><circle cx="8" cy="5.1" r=".6" fill="currentColor" stroke="none"/></svg>`,
  arrowRight: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3.5 8h9M8.8 4.2 12.5 8l-3.7 3.8"/></svg>`,
  chat: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M1.8 3.6A1.4 1.4 0 0 1 3.2 2.2h6.2a1.4 1.4 0 0 1 1.4 1.4v3.8a1.4 1.4 0 0 1-1.4 1.4H5.6L3.2 10.6V8.8A1.4 1.4 0 0 1 1.8 7.4V3.6Z"/><path d="M12.6 5.6h.2a1.4 1.4 0 0 1 1.4 1.4v3.6a1.4 1.4 0 0 1-1.4 1.4v1.8l-2.4-1.8H7.8a1.4 1.4 0 0 1-1.3-.9"/></svg>`,
  kofi: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.2 4.4h9v5.2a3 3 0 0 1-3 3h-3a3 3 0 0 1-3-3V4.4Z"/><path d="M11.2 5.6h.9a1.9 1.9 0 0 1 0 3.8h-1"/><path d="M6.7 10.2S4.6 9 4.6 7.6a1.05 1.05 0 0 1 2.1-.4 1.05 1.05 0 0 1 2.1.4c0 1.4-2.1 2.6-2.1 2.6Z" fill="currentColor" stroke="none"/></svg>`,
  winMin: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.4" stroke-linecap="round" aria-hidden="true"><path d="M3.5 8.5h9"/></svg>`,
  winMax: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.35" aria-hidden="true"><rect x="3.5" y="3.5" width="9" height="9" rx="1"/></svg>`,
  winRestore: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.35" aria-hidden="true"><rect x="3.2" y="5" width="7.8" height="7.8" rx="1"/><path d="M5.5 5V3.8a1 1 0 0 1 1-1h5.8a1 1 0 0 1 1 1v5.8a1 1 0 0 1-1 1H11"/></svg>`,
  winClose: `<svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.45" stroke-linecap="round" aria-hidden="true"><path d="m4 4 8 8M12 4l-8 8"/></svg>`,
}
