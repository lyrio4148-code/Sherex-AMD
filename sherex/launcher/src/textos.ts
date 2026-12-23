/*
 * SHEREXXX 3.0.28: what each option is called and what it does, in one or two plain sentences, for a player
 * who never opened this launcher. When it applies ("the next time the game opens") is said once, under the
 * page's title, so no text repeats it.
 */
import { t } from './i18n'

/** [name (en), name (pt), what it does (en), what it does (pt)] */
const TEXT: Record<string, [string, string, string, string]> = {
  // Screen
  console: ['Console version', 'Versão do console', 'Series S is lighter: use it on cards with 8 GB or less. Series X looks better and needs more memory.', 'Series S é mais leve: use em placas de 8 GB ou menos. Series X fica mais bonito e pede mais memória.'],
  display_mode: ['Window', 'Janela', 'Borderless fills the screen and Alt+Tab is instant. Windowed opens in a frame you can move.', 'Sem bordas ocupa a tela toda e o Alt+Tab é na hora. Em janela abre numa moldura que dá para mover.'],
  exclusiveFullscreen: ['Exclusive fullscreen', 'Tela cheia exclusiva', 'Only for those who use AMD Super Resolution (RSR). If the screen goes black, turn it off.', 'Só para quem usa o Super Resolution (RSR) da AMD. Se a tela ficar preta, desligue.'],
  fillScreen: ['When the shape of the screen differs', 'Quando o formato da tela é diferente', 'Stretch the picture to the whole screen, or keep its shape with black bars.', 'Estica a imagem na tela inteira, ou mantém o formato com bordas pretas.'],
  hdr: ['HDR', 'HDR', 'Only on an HDR monitor, with HDR on in Windows.', 'Só em monitor HDR, com o HDR ligado no Windows.'],
  resolution: ['Resolution', 'Resolução', 'The size of the picture. Lower gives more FPS.', 'O tamanho da imagem. Menor dá mais FPS.'],
  ultrawide: ['Ultrawide screen', 'Tela ultrawide', 'For 21:9 and 32:9 monitors: fills the screen and puts the map and menus in place.', 'Para monitores 21:9 e 32:9: preenche a tela e ajeita o mapa e os menus.'],
  frame_rate: ['FPS limit', 'Limite de FPS', 'The game never goes over this. A limit your PC can hold feels smoother.', 'O jogo nunca passa disso. Um limite que o seu PC segura deixa tudo mais liso.'],
  vsync: ['VSync', 'VSync', 'Removes the lines that cut the picture in motion. The controls answer a little later.', 'Tira as linhas que cortam a imagem em movimento. O controle responde um pouco mais tarde.'],
  allowTearing: ['FreeSync and G-Sync', 'FreeSync e G-Sync', 'Leave it on. Turn it off only if you see a line crossing the screen.', 'Deixe ligado. Desligue só se aparecer uma linha cortando a tela.'],
  gamma: ['Brightness', 'Brilho', 'Makes the picture lighter or darker.', 'Deixa a imagem mais clara ou mais escura.'],
  perfOverlay: ['FPS on the screen', 'FPS na tela', 'Shows FPS and the card\'s memory while you play. F9 turns it on and off.', 'Mostra o FPS e a memória da placa durante o jogo. O F9 liga e desliga.'],
  // Picture and city
  texture_detail: ['Textures', 'Texturas', 'Full is the sharpest. If things take long to load on an 8 GB card, go down 1 level.', 'Completo é o mais nítido. Se demorar para carregar numa placa de 8 GB, desça 1 nível.'],
  motion_blur: ['Motion blur', 'Borrão de movimento', 'Blurs the picture when the camera turns.', 'Borra a imagem quando a câmera gira.'],
  draw_scale: ['Draw distance', 'Distância de desenho', 'How far things show up. Lower helps the processor a lot in the city.', 'Até onde as coisas aparecem. Menor ajuda muito o processador na cidade.'],
  crowd_density: ['People on the street', 'Gente na rua', 'Fewer people is lighter for the processor.', 'Menos gente é mais leve para o processador.'],
  traffic_density: ['Traffic', 'Trânsito', 'Fewer cars is lighter for the processor.', 'Menos carros é mais leve para o processador.'],
  waterFix: ['Fix the glow on water and glass', 'Corrigir brilhos na água e no vidro', 'Removes the green and coloured stains. Uses about 800 MB more of the card, tight on 8 GB.', 'Tira as manchas verdes e coloridas. Usa uns 800 MB a mais da placa, apertado em 8 GB.'],
  rtOff: ['Sherex Light', 'Luzes Sherex', 'Experimental. Sherex makes the light in place of ray tracing and frees up to 960 MB of the card. The picture changes. In the game: F10, Lights.', 'Experimental. O Sherex faz a luz no lugar do ray tracing e libera até 960 MB da placa. A imagem muda. No jogo: F10, aba Luzes.'],
  panel_scale: ['Meter size', 'Tamanho do medidor', 'The size of the numbers F9 shows.', 'O tamanho dos números que o F9 mostra.'],
  // The card's memory
  detailGovernor: ['Lower the detail when it gets tight', 'Baixar o detalhe quando apertar', 'When the card or the processor fills up, it draws distant things simpler for a while and then puts them back.', 'Quando a placa ou o processador enche, desenha o que está longe mais simples por um tempo e depois volta.'],
  vramHold: ['Hold the memory in cutscenes', 'Segurar a memória nas cenas', 'Makes room before a heavy cutscene, so the FPS does not drop and stay low.', 'Abre espaço antes de uma cena pesada, para o FPS não cair e ficar baixo.'],
  vramSaver: ['Memory saver', 'Economia de memória', 'Turn it on only if the card\'s memory fills up.', 'Ligue só se a memória da placa encher.'],
  pipelinesDrawnOnly: ['Prepare only what you have already seen', 'Preparar só o que você já viu', 'Saves about 270 MB of the card. Something new may stutter the first time it shows up.', 'Poupa uns 270 MB da placa. Algo novo pode dar uma travadinha na primeira vez que aparece.'],
  protectTargets: ['Keep the picture on the card', 'Manter a imagem na placa', 'With the memory full, what the game draws every frame is the last to leave the card.', 'Com a memória cheia, o que o jogo desenha em todo quadro é o último a sair da placa.'],
  driverPriority: ['Keep the AMD driver on the card', 'Manter o driver da AMD na placa', 'Prevents the drop to 6 FPS that did not come back. Leave it on.', 'Evita a queda para 6 FPS que não voltava. Deixe ligado.'],
  texturesYield: ['Textures leave first', 'Texturas saem primeiro', 'With the memory full, a texture may take longer instead of the FPS dropping.', 'Com a memória cheia, uma textura pode demorar mais, em vez de o FPS cair.'],
  smallHeaps: ['Use the memory better', 'Aproveitar melhor a memória', 'Puts small pieces together so they do not waste space.', 'Junta os pedaços pequenos para não desperdiçar espaço.'],
  // Upscaling
  upscaler: ['Upscaler', 'Upscaler', 'Draws the game smaller and enlarges it with care, for more FPS. On AMD use FSR.', 'Desenha o jogo menor e aumenta com cuidado, para dar mais FPS. Na AMD use o FSR.'],
  upscaler_mode: ['Upscaler quality', 'Qualidade do upscaler', 'Quality looks better. Performance gives more FPS.', 'Qualidade fica mais bonito. Desempenho dá mais FPS.'],
  upscaler_sharpening: ['Sharpness', 'Nitidez', 'Higher makes the picture sharper.', 'Mais alto deixa a imagem mais nítida.'],
  frame_generation: ['Frame generation', 'Geração de quadros', 'Makes extra frames between the real ones, so motion looks smoother. 2× is the lightest.', 'Cria quadros a mais entre os de verdade, e o movimento fica mais fluido. 2× é o mais leve.'],
  frame_generator: ['Who makes the frames', 'Quem gera os quadros', 'XeSS is the best on AMD cards. DLSS only works on NVIDIA RTX.', 'XeSS é o melhor em placa AMD. DLSS só funciona em NVIDIA RTX.'],
  // Controls
  keyboardMouse: ['Keyboard and mouse', 'Teclado e mouse', 'On: the keyboard and mouse play. Off: the controller plays.', 'Ligado: o teclado e o mouse jogam. Desligado: o controle joga.'],
  trueKeys: ['TrueKeys', 'TrueKeys', 'Real keyboard controls: each key does what makes sense at that moment (on foot, in the car, in menus). By FiveNine.', 'Teclado de verdade: cada tecla faz o que faz sentido na hora (a pé, no carro, nos menus). De FiveNine.'],
  prompts: ['Button icons', 'Ícones dos botões', 'Which buttons the game shows in its tips. Automatic follows what you are using.', 'Que botões o jogo mostra nas dicas. Automático segue o que você está usando.'],
  psPad: ['PlayStation controller', 'Controle de PlayStation', 'Leave it on Automatic. If buttons repeat or fail with Steam or DS4Windows open, try the other two.', 'Deixe no Automático. Se os botões repetirem ou falharem com o Steam ou o DS4Windows aberto, teste os outros dois.'],
  dsTriggers: ['PS5 triggers', 'Gatilhos do PS5', 'The triggers get stiff when shooting and driving, as on the PS5.', 'Os gatilhos endurecem ao atirar e dirigir, como no PS5.'],
  dsTriggerStrength: ['Trigger strength', 'Força dos gatilhos', 'How stiff they get.', 'O quanto eles endurecem.'],
  dsLightbar: ['PS5 controller light', 'Luz do controle do PS5', 'Dynamic follows the game: with the police it flashes red and blue.', 'Dinâmica acompanha o jogo: com a polícia ela pisca vermelho e azul.'],
  dsHaptics: ['PS5 vibration', 'Vibração do PS5', 'The fine vibration of the PS5. Only with the USB cable.', 'A vibração fina do PS5. Só com o cabo USB.'],
  // Game
  skipIntro: ['Skip the opening logos', 'Pular os logos do começo', 'Goes straight to the title screen.', 'Vai direto para a tela de título.'],
  discordStatus: ['Show on Discord', 'Mostrar no Discord', 'While the game is open, your Discord says Playing Grand Theft Auto VI, with the logo and "Powered by SHEREXXX".', 'Com o jogo aberto, o seu Discord mostra "Jogando Grand Theft Auto VI", com a logo e "Powered by SHEREXXX".'],
  weatherFix: ['Unstick the weather', 'Destravar o clima', 'For when it is always the same weather, day after day. If the weather already changes, nothing looks different.', 'Para quando fica sempre o mesmo tempo, dia após dia. Se o clima já muda sozinho, você não vai notar diferença.'],
  // Mods that come along
  kerosene: ['Kerosene', 'Kerosene', 'The mod menu, for story mode. In the game: F4, or RB + left arrow.', 'O menu de mods, para o modo história. No jogo: F4, ou RB + seta para a esquerda.'],
  keroseneFresh: ['Start with the cheats off', 'Começar com as trapaças desligadas', 'Every time the game opens, the Kerosene and VISE menus forget what was on (ammo, no police, bodyguards). Your character stays.', 'A cada abertura, os menus do Kerosene e do VISE esquecem o que estava ligado (munição, sem polícia, guarda-costas). O seu personagem fica.'],
  lafyMusic: ['Lafy Music', 'Lafy Music', 'Your songs, YouTube and Spotify on the car radio. In the car, hold the left arrow and pick Lafy Music.', 'As suas músicas, YouTube e Spotify na rádio do carro. No carro, segure a seta para a esquerda e escolha Lafy Music.'],
  // Advanced
  deferLists: ['Split the work between threads', 'Dividir o trabalho entre threads', 'Helps the processor. Turn it off if the game stutters or closes.', 'Ajuda o processador. Desligue se o jogo engasgar ou fechar.'],
  asyncCompute: ['Async compute', 'Async compute', 'Experimental on AMD. If the card locks up, turn it off and restart the PC.', 'Experimental na AMD. Se a placa travar, desligue e reinicie o PC.'],
  rtHoldFrames: ['Hold ray tracing at the start', 'Segurar o ray tracing na entrada', 'Frames without ray tracing when you enter the world. Keeps AMD cards from locking up. Empty: automatic.', 'Quadros sem ray tracing ao entrar no mundo. Evita que placas AMD travem. Vazio: automático.'],
  subrenderWorkers: ['Drawing threads', 'Threads de desenho', 'How many threads prepare the picture. Leave it as it is.', 'Quantas threads preparam a imagem. Deixe como está.'],
  mipBias: ['Texture sharpness', 'Nitidez das texturas', 'Negative is sharper and heavier.', 'Negativo é mais nítido e mais pesado.'],
  streamBudget: ['Memory for loading', 'Memória para carregar', 'How much of the card the textures and models may use. Empty: automatic.', 'Quanto da placa as texturas e os modelos podem usar. Vazio: automático.'],
  cardBudget: ['Card memory limit', 'Limite da memória da placa', 'Empty: automatic. Lower only if other programs need the card.', 'Vazio: automático. Diminua só se outros programas precisarem da placa.'],
  dstorageCacheGb: ['Disk cache', 'Cache no disco', 'How much disk space the game may use to load faster.', 'Quanto espaço do disco o jogo pode usar para carregar mais rápido.'],
  scaling_mode: ['Scaling', 'Escala', 'How the smaller picture becomes the full one.', 'Como a imagem menor vira a inteira.'],
  taa: ['Smooth edges (TAA)', 'Suavizar bordas (TAA)', 'Smooths the jagged edges.', 'Suaviza as bordas serrilhadas.'],
  motion_blur_limit: ['Motion blur limit', 'Limite do borrão', 'The most the picture may blur.', 'O máximo que a imagem pode borrar.'],
  motion_blur_scale: ['Motion blur strength', 'Força do borrão', 'How much it blurs.', 'O quanto borra.'],
  sync_interval: ['Screen sync', 'Sincronia com a tela', 'Leave it on Auto.', 'Deixe no Automático.'],
  ultimateEdition: ['Ultimate Edition', 'Ultimate Edition', 'Turn it on if you own this edition.', 'Ligue se você tem esta edição.'],
  viceCityPack: ['Vice City Pack', 'Pacote Vice City', 'Turn it on if you own this pack.', 'Ligue se você tem este pacote.'],
  useMfgUnlocker: ['Unlock DLSS frame generation', 'Liberar a geração de quadros DLSS', 'For RTX 20, 30 and 40 cards.', 'Para as placas RTX 20, 30 e 40.'],
  // Folders
  gameDir: ['Game folder', 'Pasta do jogo', 'Where game_scarlett_master.exe is.', 'Onde está o game_scarlett_master.exe.'],
  larpExe: ['Sherex engine (vodka.exe)', 'Motor Sherex (vodka.exe)', 'The program that runs the game. It comes with the package.', 'O programa que roda o jogo. Vem no pacote.'],
  dataDir: ['Saves and settings', 'Saves e configurações', 'Your saves are here.', 'Os seus saves ficam aqui.'],
  cacheDir: ['Prepared shaders', 'Shaders preparados', 'May be deleted: the launcher prepares them again.', 'Pode ser apagada: o launcher prepara de novo.'],
  bindings: ['Keys file', 'Arquivo das teclas', 'Optional. Only if you use your own.', 'Opcional. Só se você usa um seu.'],
  shaderReplace: ['Replacement shaders', 'Shaders trocados', 'Leave it empty.', 'Deixe vazio.'],
}

/** An option's name and sentence, in the language shown; `label`/`about` when it has none here. */
export function optionText(key: string, label: string, about: string): { label: string; about: string } {
  const text = TEXT[key]
  return text ? { label: t(text[0], text[1]), about: t(text[2], text[3]) } : { label, about }
}
