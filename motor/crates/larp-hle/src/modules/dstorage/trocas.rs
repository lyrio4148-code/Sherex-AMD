//! Trocas de leitura (Sherex, 21/12/2026): pacotes no formato `UNOPACK1` dos mods de troca do PengVIn
//! (o primeiro: "Uno com Escada", <https://github.com/PedroRBC/Uno-VI>, código GPL-3.0-or-later; o modelo do Uno
//! é de ViktorKav, PolyForm Noncommercial 1.0.0) trocam pedaços dos arquivos do jogo lidos pelo DirectStorage:
//! o pedido do arquivo `levels.rpf` na posição P com tamanho final T recebe os bytes do pacote em vez da leitura
//! (os mesmos (posição, tamanho) que o gancho `before_read`/`after_read` do PengVIn compara). Só a troca dos bytes:
//! o F8 do mod (entregar o carro), o "turbo da escada" e a pintura branca da frota dependem do PengVIn e não vêm.
//!
//! Pacotes: os `*.pack` da pasta `trocas` ao lado do `vodka.exe` (ou da pasta em `SHEREX_TROCAS_DIR`);
//! `SHEREX_TROCAS=0` desliga. Sem a pasta, nada muda. Formato (do `src/lib.rs` do Uno-VI): `UNOPACK1`, u32 com o
//! número de pedaços; cada pedaço: u16 tamanho do nome do arquivo, u64 posição, u64 tamanho final, u8 codificação
//! (0 cru, 1 corridas de zeros), u64 tamanho dos dados, o nome, os dados. Um pedaço repetido vale o último.
//! Os pacotes trazem páginas do próprio jogo: ficam no PC de quem tem o jogo, nunca no pacote público.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

/// Os pedaços de um arquivo do jogo: (posição, tamanho final) -> bytes.
pub(super) type Pedacos = HashMap<(u64, u32), Box<[u8]>>;

/// Por nome de arquivo (minúsculo, sem pasta).
struct Trocas {
    arquivos: HashMap<String, Pedacos>,
}

static TROCAS: OnceLock<Option<Trocas>> = OnceLock::new();
static TROCADOS: AtomicU64 = AtomicU64::new(0);

fn ligado() -> bool {
    !std::env::var("SHEREX_TROCAS").is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false"))
}

fn pasta() -> Option<PathBuf> {
    if let Some(d) = std::env::var_os("SHEREX_TROCAS_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(d));
    }
    Some(std::env::current_exe().ok()?.parent()?.join("trocas"))
}

/// Os pedaços para o arquivo `caminho` que o título abre, se algum pacote troca pedaços dele.
pub(super) fn do_arquivo(caminho: &str) -> Option<&'static Pedacos> {
    let trocas = TROCAS.get_or_init(carregar).as_ref()?;
    let nome = caminho.rsplit(['/', '\\']).next().unwrap_or(caminho).to_ascii_lowercase();
    let pedacos = trocas.arquivos.get(&nome)?;
    tracing::info!(arquivo = nome, pedacos = pedacos.len(), "trocas de leitura: arquivo aberto com pedacos trocados");
    Some(pedacos)
}

/// Conta uma troca feita (o log diz as primeiras e depois a cada 200).
pub(super) fn trocado(posicao: u64, tamanho: u32) {
    let n = TROCADOS.fetch_add(1, Ordering::Relaxed) + 1;
    if n <= 3 || n % 200 == 0 {
        tracing::info!(n, posicao, tamanho, "trocas de leitura: pedaco trocado (o jogo leu do pacote, nao do arquivo)");
    }
}

fn carregar() -> Option<Trocas> {
    if !ligado() {
        tracing::info!("trocas de leitura: desligadas (SHEREX_TROCAS=0)");
        return None;
    }
    let pasta = pasta()?;
    let Ok(lista) = std::fs::read_dir(&pasta) else {
        tracing::debug!(pasta = %pasta.display(), "trocas de leitura: sem a pasta, nada trocado");
        return None;
    };
    let mut pacotes: Vec<PathBuf> = lista
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("pack")))
        .collect();
    pacotes.sort();
    let mut arquivos: HashMap<String, Pedacos> = HashMap::new();
    let (mut total, mut bytes) = (0usize, 0usize);
    for p in &pacotes {
        match ler_pacote(p) {
            Ok(pedacos) => {
                let n = pedacos.len();
                for (nome, posicao, tamanho, dados) in pedacos {
                    bytes += dados.len();
                    arquivos.entry(nome).or_default().insert((posicao, tamanho), dados);
                }
                total += n;
                tracing::info!(pacote = %p.display(), pedacos = n, "trocas de leitura: pacote carregado");
            }
            Err(erro) => tracing::warn!(pacote = %p.display(), erro, "trocas de leitura: pacote recusado (nada dele e usado)"),
        }
    }
    if arquivos.is_empty() {
        return None;
    }
    let nomes: Vec<&str> = arquivos.keys().map(String::as_str).collect();
    tracing::info!(
        pacotes = pacotes.len(),
        pedacos = total,
        mb = bytes >> 20,
        arquivos = nomes.join(", "),
        "trocas de leitura: ligadas (Sherex; formato UNOPACK1 do PengVIn; SHEREX_TROCAS=0 desliga)"
    );
    Some(Trocas { arquivos })
}

/// Um pedaço lido: (arquivo em minúsculas, posição, tamanho final, bytes decodificados).
type Lido = (String, u64, u32, Box<[u8]>);

fn ler_pacote(caminho: &Path) -> Result<Vec<Lido>, String> {
    let blob = std::fs::read(caminho).map_err(|e| format!("leitura: {e}"))?;
    ler_bytes(&blob)
}

fn ler_bytes(blob: &[u8]) -> Result<Vec<Lido>, String> {
    if blob.len() < 12 || &blob[..8] != b"UNOPACK1" {
        return Err("nao e um pacote UNOPACK1".into());
    }
    let contagem = u32::from_le_bytes(blob[8..12].try_into().unwrap()) as usize;
    let mut cur = 12usize;
    let mut saida = Vec::with_capacity(contagem.min(4096));
    for i in 0..contagem {
        let cab = blob.get(cur..cur + 27).ok_or_else(|| format!("pedaco {i}: cabecalho cortado"))?;
        cur += 27;
        let nome_len = u16::from_le_bytes([cab[0], cab[1]]) as usize;
        let posicao = u64::from_le_bytes(cab[2..10].try_into().unwrap());
        let tamanho = u64::from_le_bytes(cab[10..18].try_into().unwrap());
        let tipo = cab[18];
        let dados_len = usize::try_from(u64::from_le_bytes(cab[19..27].try_into().unwrap()))
            .map_err(|_| format!("pedaco {i}: tamanho dos dados grande demais"))?;
        let tamanho = u32::try_from(tamanho).map_err(|_| format!("pedaco {i}: tamanho final acima de 4 GiB"))?;
        let nome = blob.get(cur..cur + nome_len).ok_or_else(|| format!("pedaco {i}: nome cortado"))?;
        cur += nome_len;
        if nome.is_empty() {
            return Err(format!("pedaco {i}: sem nome de arquivo"));
        }
        let nome = String::from_utf8_lossy(nome);
        let nome = nome.rsplit(['/', '\\']).next().unwrap_or("").to_ascii_lowercase();
        let dados = blob.get(cur..cur + dados_len).ok_or_else(|| format!("pedaco {i}: dados cortados"))?;
        cur += dados_len;
        let bytes = match tipo {
            0 if dados.len() == tamanho as usize => dados.to_vec().into_boxed_slice(),
            0 => return Err(format!("pedaco {i}: cru com tamanho errado")),
            1 => corridas_de_zeros(dados, tamanho as usize).map_err(|e| format!("pedaco {i}: {e}"))?,
            t => return Err(format!("pedaco {i}: codificacao {t} desconhecida")),
        };
        saida.push((nome, posicao, tamanho, bytes));
    }
    Ok(saida)
}

/// A codificação 1 do Uno-VI (`decode_zrun`): byte diferente de 0 é ele mesmo; 0 seguido de n (< 255) são n zeros;
/// 0, 255 e um u32 são esse número de zeros.
fn corridas_de_zeros(cod: &[u8], esperado: usize) -> Result<Box<[u8]>, &'static str> {
    let mut out = vec![0u8; esperado];
    let (mut pos, mut i) = (0usize, 0usize);
    while i < cod.len() {
        let b = cod[i];
        i += 1;
        if b != 0 {
            *out.get_mut(pos).ok_or("passa do tamanho")? = b;
            pos += 1;
            continue;
        }
        let tag = *cod.get(i).ok_or("corrida cortada")?;
        i += 1;
        let n = if tag < 255 {
            usize::from(tag)
        } else {
            let raw = cod.get(i..i + 4).ok_or("corrida longa cortada")?;
            i += 4;
            u32::from_le_bytes(raw.try_into().unwrap()) as usize
        };
        pos = pos.checked_add(n).ok_or("posicao estoura")?;
        if pos > esperado {
            return Err("corrida passa do tamanho");
        }
    }
    if pos != esperado {
        return Err("tamanho decodificado diferente do anunciado");
    }
    Ok(out.into_boxed_slice())
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// Um pacote com os pedaços dados: (arquivo, posição, tamanho final, codificação, dados).
    pub(in super::super) fn pacote(pedacos: &[(&str, u64, u64, u8, &[u8])]) -> Vec<u8> {
        let mut b = b"UNOPACK1".to_vec();
        b.extend_from_slice(&(pedacos.len() as u32).to_le_bytes());
        for (nome, pos, tam, tipo, dados) in pedacos {
            b.extend_from_slice(&(nome.len() as u16).to_le_bytes());
            b.extend_from_slice(&pos.to_le_bytes());
            b.extend_from_slice(&tam.to_le_bytes());
            b.push(*tipo);
            b.extend_from_slice(&(dados.len() as u64).to_le_bytes());
            b.extend_from_slice(nome.as_bytes());
            b.extend_from_slice(dados);
        }
        b
    }

    #[test]
    fn le_pedacos_crus_e_de_corridas() {
        // "AB" + 3 zeros + "C" + 300 zeros (corrida longa): 306 bytes.
        let mut rle = vec![b'A', b'B', 0, 3, b'C', 0, 255];
        rle.extend_from_slice(&300u32.to_le_bytes());
        let blob = pacote(&[
            ("x64/LEVELS.rpf", 10, 4, 0, b"cru!"),
            ("levels.rpf", 20, 306, 1, &rle),
        ]);
        let lidos = ler_bytes(&blob).unwrap();
        assert_eq!(lidos.len(), 2);
        assert_eq!((lidos[0].0.as_str(), lidos[0].1, lidos[0].2, &*lidos[0].3), ("levels.rpf", 10, 4, &b"cru!"[..]));
        let d = &lidos[1].3;
        assert_eq!(d.len(), 306);
        assert_eq!(&d[..6], b"AB\0\0\0C");
        assert!(d[6..].iter().all(|&x| x == 0));
    }

    #[test]
    fn recusa_pacote_estragado() {
        assert!(ler_bytes(b"NAOEPACK\0\0\0\0").is_err());
        let blob = pacote(&[("levels.rpf", 0, 5, 0, b"cru!")]);
        assert!(ler_bytes(&blob).is_err(), "cru com tamanho errado");
        let blob = pacote(&[("levels.rpf", 0, 2, 1, &[0, 5])]);
        assert!(ler_bytes(&blob).is_err(), "corrida passa do tamanho");
        let mut blob = pacote(&[("levels.rpf", 0, 4, 0, b"cru!")]);
        blob.truncate(blob.len() - 1);
        assert!(ler_bytes(&blob).is_err(), "dados cortados");
        let blob = pacote(&[("levels.rpf", 0, 4, 9, b"cru!")]);
        assert!(ler_bytes(&blob).is_err(), "codificacao desconhecida");
    }

    /// O pacote de verdade do Uno-VI, se estiver no PC (C:\Dev\VIctory8GB\ref-uno-vi\uno.pack): 244 pedaços do
    /// levels.rpf, 29,7 MB decodificados (conferido com o leitor em Python em 21/12).
    #[test]
    fn le_o_uno_pack_de_verdade_se_houver() {
        let p = Path::new(r"C:\Dev\VIctory8GB\ref-uno-vi\uno.pack");
        if !p.is_file() {
            return;
        }
        let lidos = ler_pacote(p).unwrap();
        assert_eq!(lidos.len(), 244);
        assert!(lidos.iter().all(|l| l.0 == "levels.rpf" && l.3.len() == l.2 as usize));
        let total: usize = lidos.iter().map(|l| l.3.len()).sum();
        assert_eq!(total >> 20, 29);
    }
}
