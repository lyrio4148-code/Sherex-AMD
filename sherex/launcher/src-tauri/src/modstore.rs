//! Sherex AMD 3.0.28 (22/12/2026): a loja de mods. O pacote do Sherex leva só o essencial (Kerosene, ViceHook, VISE e
//! Lafy Music); o resto o jogador baixa e instala daqui, com um clique, e liga, desliga, reseta ou remove na mesma tela.
//!
//! `modstore.json` é o catálogo, gerado por `ferramentas\montar-loja-de-mods.py`: cada arquivo com o endereço dele no
//! GitHub, o tamanho e o SHA-256. O launcher só baixa dos servidores do GitHub ([`allowed`]), só instala o que confere
//! com o SHA-256 do catálogo, nunca escreve por cima de um arquivo que já existe e não roda nada do que baixa, com uma
//! exceção: o instalador das marcas reais ([`run_logos`]), que monta o mod a partir do jogo do próprio jogador e só roda
//! depois de ele aceitar.
//!
//! Os arquivos de um zip vão para onde o mapa do catálogo diz ([`destinations`]); instaladores, textos e as DLLs dos
//! hooks (que já vêm no Sherex) ficam de fora ([`skipped`]). As teclas que o Sherex muda (nada de F1 a F12 nem de
//! teclado numérico) entram no arquivo de configuração já na instalação ([`ini_set`]), e o original guardado para o
//! reset é o já ajustado.
//!
//! Os saves da história ([`install_save`]) vêm do mesmo catálogo; o save do jogador vai antes para a biblioteca.
//!
//! O catálogo se atualiza sozinho, sem versão nova do Sherex ([`refresh`]): o novo vem da release `mods-1` do nosso
//! repositório, passa pelas mesmas regras do que vem no launcher ([`check`]) e só vale se for mais novo que ele.

use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::{Mutex, RwLock},
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

use crate::{modclean, mods, saves};

/// Baixados à mão (ou copiados de outro PC): com o mesmo nome e SHA-256 do catálogo, entram sem baixar de novo.
const LOCAL: &str = "mods-baixados";

#[derive(Clone, Debug, Deserialize)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub sha256: String,
    pub url: String,
    /// `[prefixo no zip, destino]`; destino nulo deixa de fora.
    #[serde(default)]
    pub map: Vec<(String, Option<String>)>,
    /// O próprio arquivo é o mod (não é um zip).
    #[serde(default)]
    pub single: bool,
    /// Os arquivos do mod estão num zip guardado dentro deste `.exe` do zip baixado (o instalador do autor). O launcher lê
    /// de lá e nunca roda o `.exe`.
    #[serde(default)]
    pub inside: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Mod {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub blocked: String,
    #[serde(default)]
    pub needs: Vec<String>,
    #[serde(default)]
    pub special: String,
    /// `[arquivo, seção, chave, valor]` posto na configuração ao instalar.
    #[serde(default)]
    pub preset: Vec<(String, String, String, String)>,
    #[serde(default)]
    pub files: Vec<Asset>,
    #[serde(default)]
    pub main: Vec<String>,
    /// A página do autor, de um mod que não está no GitHub: o jogador baixa lá e instala o zip pela aba Mods.
    #[serde(default)]
    pub page: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SavePoint {
    pub id: String,
    pub pack: String,
    pub slot: String,
    pub chapter: u32,
    pub name: String,
    pub mission: u32,
    pub percent: u32,
    pub next: String,
}

#[derive(Debug, Deserialize)]
struct Catalog {
    /// Muda quando um launcher antigo não saberia instalar o que está nele.
    format: u32,
    /// Quando foi feito (AAAAMMDDhhmm).
    revision: u64,
    mods: Vec<Mod>,
    packs: BTreeMap<String, Asset>,
    saves: Vec<SavePoint>,
}

const CATALOG: &str = include_str!("modstore.json");

const FORMAT: u32 = 1;
/// O catálogo mais novo, na release dos mods do nosso repositório.
const NEWER: &str = "https://github.com/lyrio4148-code/Sherex-AMD/releases/download/mods-1/modstore.json";
/// O último catálogo baixado, na pasta das configurações do launcher.
const SAVED: &str = "loja-de-mods.json";

struct Shelf {
    catalog: Catalog,
    text: String,
}

static SHELF: RwLock<Option<&'static Shelf>> = RwLock::new(None);

fn shelf() -> &'static Shelf {
    if let Some(shelf) = *SHELF.read().unwrap_or_else(|e| e.into_inner()) {
        return shelf;
    }
    let built = Shelf { catalog: serde_json::from_str(CATALOG).expect("modstore.json"), text: CATALOG.into() };
    *SHELF.write().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(|| Box::leak(Box::new(built)))
}

fn catalog() -> &'static Catalog {
    &shelf().catalog
}

/// Lê um catálogo que não veio com o launcher: só com endereços do GitHub, SHA-256 inteiros e destinos dentro das pastas
/// dos mods, como o que vem nele.
fn check(text: &str) -> Result<Catalog> {
    let catalog: Catalog = serde_json::from_str(text).context("a lista de mods veio quebrada")?;
    ensure!(catalog.format == FORMAT, "esta lista de mods precisa de um launcher mais novo");
    ensure!(!catalog.mods.is_empty(), "a lista de mods veio vazia");
    let mut ids = std::collections::BTreeSet::new();
    for item in &catalog.mods {
        ensure!(ids.insert(item.id.as_str()), "mod repetido na lista: {}", item.id);
        ensure!(["", "coop", "logos", "s21"].contains(&item.special.as_str()), "{}: tipo desconhecido", item.id);
        ensure!(item.main.iter().chain(item.preset.iter().map(|p| &p.0)).all(|f| safe(f)), "{}: destino inválido", item.id);
        ensure!(item.page.is_empty() || known_site(&item.page), "{}: página desconhecida", item.id);
    }
    for asset in catalog.mods.iter().flat_map(|m| &m.files).chain(catalog.packs.values()) {
        ensure!(allowed(&asset.url), "{}: endereço fora do GitHub", asset.name);
        ensure!(asset.sha256.len() == 64 && asset.sha256.bytes().all(|b| b.is_ascii_hexdigit()), "{}: sem SHA-256", asset.name);
        let inside = |dest: &str| dest.is_empty() || safe(&format!("{}/x", dest.trim_end_matches('/')));
        ensure!(asset.map.iter().filter_map(|(_, d)| d.as_deref()).all(inside), "{}: destino inválido", asset.name);
    }
    Ok(catalog)
}

/// Passa a usar `text`, se for mais novo que o catálogo de agora.
fn take(text: String) -> Result<bool> {
    let new = check(&text)?;
    let mut now = SHELF.write().unwrap_or_else(|e| e.into_inner());
    if now.is_some_and(|shelf| shelf.catalog.revision >= new.revision) {
        return Ok(false);
    }
    *now = Some(Box::leak(Box::new(Shelf { catalog: new, text })));
    Ok(true)
}

/// Ao abrir: o último catálogo baixado, se ainda for mais novo que o do launcher.
pub fn load_saved(base: &Path) {
    shelf();
    if let Ok(text) = fs::read_to_string(base.join(SAVED)) {
        let _ = take(text);
    }
}

/// Procura um catálogo mais novo. `true` quando achou, e ele já vale.
pub fn refresh(base: &Path) -> Result<bool> {
    shelf();
    let mut response = client(Duration::from_secs(40))?
        .get(NEWER)
        .send()
        .context("sem resposta do GitHub: confira a internet e tente de novo")?;
    if response.status().as_u16() == 404 {
        return Ok(false);
    }
    ensure!(response.status().is_success(), "o GitHub respondeu {}: tente daqui a pouco", response.status());
    let mut text = String::new();
    (&mut response).take(8 << 20).read_to_string(&mut text).context("o download da lista de mods parou no meio")?;
    let newer = take(text.clone())?;
    if newer {
        fs::write(base.join(SAVED), text).context("guardar a lista de mods")?;
    }
    Ok(newer)
}

/// O catálogo para a tela: o JSON inteiro, com o tamanho do download no lugar da lista de arquivos.
pub fn listing() -> serde_json::Value {
    let mut all: serde_json::Value = serde_json::from_str(&shelf().text).expect("modstore.json");
    for item in all["mods"].as_array_mut().into_iter().flatten().filter_map(|m| m.as_object_mut()) {
        let files = item.remove("files").unwrap_or_default();
        let size: u64 = files.as_array().into_iter().flatten().filter_map(|f| f["size"].as_u64()).sum();
        item.insert("size".into(), size.into());
        for inner in ["main", "preset", "vise"] {
            item.remove(inner);
        }
    }
    all
}

fn find(id: &str) -> Result<&'static Mod> {
    catalog().mods.iter().find(|m| m.id == id).with_context(|| format!("mod {id} não está na loja"))
}

/// Uma página dos sites de mods que a loja aponta (só abre no navegador; o launcher não baixa nada deles).
fn known_site(url: &str) -> bool {
    url.strip_prefix("https://").and_then(|u| u.split_once('/')).is_some_and(|(host, path)| {
        ["gta6-mods.fr", "libertycity.net"].contains(&host) && path.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_./".contains(&b))
    })
}

/// A página de um mod da loja: o repositório dele no GitHub ou a página do autor, só dos que estão no catálogo.
pub fn page(id: &str) -> Result<String> {
    if let Some(item) = catalog().mods.iter().find(|m| m.id == id && !m.page.is_empty()) {
        ensure!(known_site(&item.page), "endereço inesperado: {}", item.page);
        return Ok(item.page.clone());
    }
    let all: serde_json::Value = serde_json::from_str(&shelf().text).expect("modstore.json");
    let repo = all["mods"].as_array().into_iter().flatten().find(|m| m["id"] == id).and_then(|m| m["repo"].as_str());
    let repo = repo.with_context(|| format!("mod {id} não tem página"))?;
    let plain = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
    let parts: Vec<&str> = repo.split('/').collect();
    anyhow::ensure!(parts.len() == 2 && parts.iter().all(|p| plain(p)), "endereço inesperado: {repo}");
    Ok(format!("https://github.com/{repo}"))
}

#[test]
fn a_newer_list_only_counts_when_it_follows_the_rules() {
    let now = check(CATALOG).expect("o catálogo do launcher segue as próprias regras");
    let changed = |edit: &dyn Fn(&mut serde_json::Value)| {
        let mut all: serde_json::Value = serde_json::from_str(CATALOG).unwrap();
        edit(&mut all);
        all.to_string()
    };
    let with_files = now.mods.iter().position(|m| !m.files.is_empty()).unwrap();
    assert!(check(&changed(&|c| c["mods"][with_files]["files"][0]["url"] = "https://exemplo.com/x.zip".into())).is_err());
    assert!(check(&changed(&|c| c["mods"][with_files]["files"][0]["sha256"] = "abc".into())).is_err());
    assert!(check(&changed(&|c| c["mods"][with_files]["main"] = serde_json::json!(["../vodka.exe"]))).is_err());
    assert!(check(&changed(&|c| c["mods"][with_files]["files"][0]["map"] = serde_json::json!([["", "../"]]))).is_err());
    assert!(check(&changed(&|c| c["mods"][with_files]["special"] = "outro".into())).is_err());
    assert!(check(&changed(&|c| c["format"] = 2.into())).is_err());
    // Um igual ou mais velho não troca nada.
    shelf();
    assert!(!take(CATALOG.into()).unwrap());
}

#[test]
fn every_page_is_a_github_repository_or_the_authors_on_a_known_site() {
    for item in &catalog().mods {
        let url = page(&item.id).unwrap();
        assert!(url.starts_with("https://github.com/") || (!item.page.is_empty() && known_site(&url)), "{}", item.id);
    }
    assert!(page("não existe").is_err());
    for url in ["http://gta6-mods.fr/x", "https://gta6-mods.fr.evil.net/x", "https://evil.net/gta6-mods.fr/", "https://gta6-mods.fr/x?y=1&z", "https://gta6-mods.fr"] {
        assert!(!known_site(url), "{url}");
    }
}

fn native(path: &str) -> String {
    path.replace('/', "\\")
}

/// Quais mods da loja já estão no jogo: pelo registro da loja ou pelos arquivos principais.
pub fn installed(root: &Path) -> Result<BTreeMap<String, mods::Here>> {
    let state = mods::list(root)?;
    Ok(catalog()
        .mods
        .iter()
        .filter_map(|m| {
            let main: Vec<String> = m.main.iter().map(|f| native(f)).collect();
            let here = if m.special == "coop" {
                state.coop.then(|| mods::Here { id: "coop".into(), enabled: true, version: String::new() })
            } else {
                mods::here(root, &state, &m.id, &main)
            };
            Some((m.id.clone(), here?))
        })
        .collect())
}

/// Só os servidores do GitHub, por HTTPS.
fn allowed(url: &str) -> bool {
    url.strip_prefix("https://").and_then(|rest| rest.split('/').next()).is_some_and(|host| {
        matches!(
            host,
            "github.com" | "objects.githubusercontent.com" | "release-assets.githubusercontent.com" | "raw.githubusercontent.com"
        )
    })
}

/// O andamento para a tela.
#[derive(Clone, Debug, Serialize)]
pub struct Progress {
    pub id: String,
    /// `download`, `install` ou `build`.
    pub stage: &'static str,
    pub bytes: u64,
    pub total: u64,
}

pub type Report<'a> = &'a mut dyn FnMut(Progress);

fn sha_of(mut from: impl Read) -> std::io::Result<(u64, String)> {
    let (mut hasher, mut buffer, mut size) = (Sha256::new(), vec![0u8; 1 << 18], 0u64);
    loop {
        let n = from.read(&mut buffer)?;
        if n == 0 {
            return Ok((size, hex(&hasher.finalize())));
        }
        size += n as u64;
        hasher.update(&buffer[..n]);
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn client(limit: Duration) -> Result<reqwest::blocking::Client> {
    Ok(reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(limit)
        .user_agent("Sherex-AMD-Launcher")
        .redirect(reqwest::redirect::Policy::custom(|to| {
            if to.previous().len() > 5 || !allowed(to.url().as_str()) { to.error("endereço fora do GitHub") } else { to.follow() }
        }))
        .build()?)
}

/// Baixa `asset` para um arquivo temporário em `root` e confere tamanho e SHA-256; ou usa o de [`LOCAL`].
fn fetch(root: &Path, id: &str, asset: &Asset, report: Report) -> Result<fs::File> {
    let local = root.join(LOCAL).join(&asset.name);
    if let Ok(mut file) = fs::File::open(&local)
        && file.metadata().is_ok_and(|m| m.len() == asset.size)
        && sha_of(&mut file)?.1 == asset.sha256
    {
        file.seek(SeekFrom::Start(0))?;
        return Ok(file);
    }
    ensure!(allowed(&asset.url), "endereço fora do GitHub: {}", asset.url);
    let mut response =
        client(Duration::from_secs(60 * 60))?.get(&asset.url).send().context("sem resposta do GitHub: confira a internet e tente de novo")?;
    if response.status().as_u16() == 404 {
        bail!("{} não está mais no GitHub do autor", asset.name);
    }
    ensure!(response.status().is_success(), "o GitHub respondeu {}: tente daqui a pouco", response.status());
    let mut temp = NamedTempFile::new_in(root).context("criar o arquivo do download na pasta do jogo")?;
    let (mut hasher, mut buffer, mut bytes, mut last) = (Sha256::new(), vec![0u8; 1 << 16], 0u64, Instant::now());
    let mut tell = |bytes| report(Progress { id: id.into(), stage: "download", bytes, total: asset.size });
    tell(0);
    loop {
        let n = response.read(&mut buffer).context("o download parou no meio: tente de novo")?;
        if n == 0 {
            break;
        }
        bytes += n as u64;
        ensure!(bytes <= asset.size, "{} veio maior que o do catálogo: não instalado", asset.name);
        hasher.update(&buffer[..n]);
        temp.write_all(&buffer[..n]).context("gravar o download (falta espaço no disco?)")?;
        if last.elapsed() >= Duration::from_millis(120) {
            tell(bytes);
            last = Instant::now();
        }
    }
    tell(bytes);
    ensure!(
        bytes == asset.size && hex(&hasher.finalize()) == asset.sha256,
        "{} mudou desde que foi conferido (o autor trocou o arquivo?): por segurança, não foi instalado",
        asset.name
    );
    let mut file = temp.into_file();
    file.seek(SeekFrom::Start(0))?;
    Ok(file)
}

/// Extensões que nunca entram: instaladores, textos e código.
const SKIP_EXT: &[&str] = &[
    ".bat", ".cmd", ".ps1", ".sh", ".msi", ".md", ".pdb", ".lib", ".exp", ".h", ".hpp", ".cpp", ".c", ".rs", ".patch", ".sha256",
    ".url", ".py",
];
/// Os hooks e carregadores que já vêm no Sherex, e listas.
const SKIP_NAMES: &[&str] = &[
    "xinput1_4.dll", "vicehook.dll", "vicehook.ini", "vise_core.dll", "vise.ini", "vise-luau.asi", "winmm.dll",
    "phone_kit_runtime.luau", "sha256sums.txt", "mods.json", "vicemod.json", ".gitignore",
];
/// Textos que acompanham o mod, pelo começo do nome.
const SKIP_START: &[&str] = &[
    "readme", "license", "licence", "copying", "changelog", "leia", "leeme", "lisezmoi", "credits", "notice", "thirdparty",
    "third-party", "third_party", "third party", "install", "uninstall",
];

/// O arquivo do zip fica de fora. O mesmo filtro do gerador do catálogo (`pula`, em `montar-loja-de-mods.py`).
fn skipped(path: &str) -> bool {
    let path = path.replace('\\', "/").to_ascii_lowercase();
    let (dirs, name) = path.rsplit_once('/').unwrap_or(("", &path));
    let licence = name.contains("license") || name.contains("licence");
    SKIP_EXT.iter().any(|e| name.ends_with(e))
        || SKIP_NAMES.contains(&name)
        || (SKIP_START.iter().any(|s| name.starts_with(s)) && !name.replace(".txt", "").replace(".port", "").contains('.'))
        || (licence && ![".luau", ".asi", ".dll", ".png", ".json"].iter().any(|e| name.ends_with(e)))
        || dirs.split('/').any(|d| ["license", "licence", "licenses", "licences"].contains(&d))
        || (name.ends_with(".exe") && ["setup", "install", "update"].iter().any(|w| name.contains(w)))
}

/// O que sobra de `path` depois do prefixo do mapa (`*/` = qualquer primeira pasta), sem olhar maiúsculas.
fn after<'a>(prefix: &str, path: &'a str) -> Option<&'a str> {
    if let Some(prefix) = prefix.strip_prefix("*/") {
        return path.split_once('/').and_then(|(_, rest)| after(prefix, rest));
    }
    let head = path.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix).then(|| &path[prefix.len()..])
}

/// Para onde vão os arquivos de um zip: `(posição na lista, destino relativo à pasta do jogo)`. `all`: sem o filtro
/// ([`skipped`]), para o que é nosso (o co-op leva as licenças).
fn destinations(names: &[String], map: &[(String, Option<String>)], all: bool) -> Result<Vec<(usize, String)>> {
    let mut out: Vec<(usize, String)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for (i, name) in names.iter().enumerate() {
        let path = name.replace('\\', "/");
        if path.ends_with('/') || (!all && skipped(&path)) {
            continue;
        }
        let Some((rest, dest)) = map.iter().find_map(|(p, d)| after(p, &path).map(|rest| (rest, d))) else { continue };
        let Some(dest) = dest else { continue };
        let dest = if dest.ends_with('/') { format!("{dest}{rest}") } else { dest.clone() };
        ensure!(safe(&dest), "o caminho {name} sai da pasta dos mods: não instalado");
        if seen.insert(dest.to_ascii_lowercase()) {
            out.push((i, native(&dest)));
        }
    }
    Ok(out)
}

/// O destino fica dentro das pastas dos mods.
fn safe(dest: &str) -> bool {
    let parts: Vec<&str> = dest.split('/').collect();
    parts.len() > 1
        && ["mods", "plugins", "scripts", "trocas", "coop"].contains(&parts[0])
        && parts.iter().all(|p| !p.is_empty() && *p != "." && *p != ".." && !p.contains([':', '\0']))
}

/// Põe `key = value` na seção `section` de um `.ini` (vazia: na primeira linha com essa chave, em qualquer seção; se não
/// houver, no alto). O resto do texto fica igual.
fn ini_set(text: &str, section: &str, key: &str, value: &str) -> String {
    let nl = if text.contains("\r\n") || text.is_empty() { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(str::to_owned).collect();
    let head = |l: &str| l.trim().strip_prefix('[').and_then(|l| l.split_once(']')).map(|(name, _)| name.trim().to_owned());
    let start = if section.is_empty() {
        Some(0)
    } else {
        lines.iter().position(|l| head(l).is_some_and(|h| h.eq_ignore_ascii_case(section))).map(|i| i + 1)
    };
    let Some(start) = start else {
        if lines.last().is_some_and(|l| !l.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.push(format!("[{section}]"));
        lines.push(format!("{key} = {value}"));
        return lines.join(nl) + nl;
    };
    let end = if section.is_empty() {
        lines.len()
    } else {
        lines[start..].iter().position(|l| head(l).is_some()).map_or(lines.len(), |n| start + n)
    };
    let at = (start..end).find(|&i| {
        let l = lines[i].trim_start();
        !l.starts_with([';', '#']) && l.split_once('=').is_some_and(|(k, _)| k.trim().eq_ignore_ascii_case(key))
    });
    match at {
        Some(i) => {
            let (left, right) = lines[i].split_once('=').map(|(a, b)| (a.to_owned(), b.to_owned())).unwrap_or_default();
            let gap = if right.starts_with(' ') || right.is_empty() && left.ends_with(' ') { " " } else { "" };
            // Um comentário no fim da linha fica.
            let note = right.find([';', '#']).map(|p| format!(" {}", right[p..].trim_end())).unwrap_or_default();
            lines[i] = format!("{left}={gap}{value}{note}");
        }
        None => lines.insert(start, format!("{key} = {value}")),
    }
    lines.join(nl) + nl
}

trait Bytes: Read + Seek + Send {}
impl<T: Read + Seek + Send> Bytes for T {}
type Zip = zip::ZipArchive<Box<dyn Bytes>>;

/// O zip baixado; com `inside`, o que está dentro daquele `.exe` dele.
fn open_zip(file: fs::File, inside: &str) -> Result<Zip> {
    let mut zip: Zip = zip::ZipArchive::new(Box::new(file) as Box<dyn Bytes>).context("o arquivo baixado não é um .zip válido")?;
    if inside.is_empty() {
        return Ok(zip);
    }
    let mut exe = Vec::new();
    zip.by_name(inside).with_context(|| format!("o zip não tem o {inside}"))?.take(1 << 30).read_to_end(&mut exe)?;
    let held = held_zip(&exe).with_context(|| format!("não achei os arquivos do mod dentro do {inside}"))?;
    zip::ZipArchive::new(Box::new(io::Cursor::new(exe[held].to_vec())) as Box<dyn Bytes>).context("os arquivos dentro do instalador vieram quebrados")
}

/// Onde está o zip guardado no meio de `bytes`: do fim dele (a marca, o tamanho e a posição da lista de arquivos) sai o
/// começo, que tem de ser um arquivo de zip.
fn held_zip(bytes: &[u8]) -> Option<std::ops::Range<usize>> {
    let word = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize);
    let mut end = bytes.len();
    loop {
        let at = bytes[..end].windows(4).rposition(|w| w == b"PK\x05\x06")?;
        end = at + 3;
        let Some((size, offset)) = word(at + 12).zip(word(at + 16)) else { continue };
        let Some(note) = bytes.get(at + 20..at + 22).map(|n| usize::from(u16::from_le_bytes([n[0], n[1]]))) else { continue };
        if let Some(start) = at.checked_sub(size).and_then(|list| list.checked_sub(offset))
            && bytes[start..].starts_with(b"PK\x03\x04")
            && at + 22 + note <= bytes.len()
        {
            return Some(start..at + 22 + note);
        }
    }
}

/// Uma instalação de cada vez.
static BUSY: Mutex<()> = Mutex::new(());

#[derive(Debug, Serialize)]
pub struct Done {
    pub message: String,
    /// Os mods que entraram: o pedido e os que ele precisa.
    pub added: Vec<String>,
}

/// Instala (ou atualiza) o mod `id` da loja em `root`; antes dele, os que ele precisa. `game` é a pasta do jogo.
pub fn install(root: &Path, game: &Path, id: &str, report: Report) -> Result<Done> {
    let _one = BUSY.try_lock().ok().context("espere a outra instalação terminar")?;
    let mut done = Done { message: String::new(), added: Vec::new() };
    let item = find(id)?;
    let have = installed(root)?;
    for need in item.needs.iter().filter(|n| !have.contains_key(n.as_str())) {
        one(root, game, find(need)?, report)?;
        done.added.push(need.clone());
    }
    done.message = one(root, game, item, report)?;
    done.added.push(id.into());
    Ok(done)
}

fn one(root: &Path, game: &Path, item: &Mod, report: Report) -> Result<String> {
    ensure!(item.blocked.is_empty(), "{}: {}", item.name, item.blocked);
    ensure!(!item.files.is_empty(), "{} não está no GitHub: baixe na página do autor e instale o .zip em Mods > Instalados", item.name);
    ensure!(!modclean::game_open(root), "feche o jogo antes de instalar um mod");
    let mut files = Vec::new();
    for asset in &item.files {
        files.push(fetch(root, &item.id, asset, report)?);
    }
    report(Progress { id: item.id.clone(), stage: "install", bytes: 0, total: 0 });

    // Uma versão nova: o que o jogador mudou nas configurações volta depois.
    let before = installed(root)?.remove(&item.id).filter(|h| h.id.starts_with("m:") || h.id.starts_with("f:"));
    let mut changed = Vec::new();
    if let Some(name) = before.as_ref().and_then(|h| h.id.strip_prefix("m:")) {
        for rel in mods::originals_of(root, name) {
            if let (Ok(now), Ok(then)) = (fs::read(root.join(&rel)), fs::read(root.join(mods::ORIGINALS).join(&rel)))
                && now != then
            {
                changed.push((rel, now));
            }
        }
    }
    if item.special == "logos" {
        if let Some(before) = &before {
            mods::remove(root, &before.id)?;
        }
        return run_logos(root, game, item, files.remove(0), report);
    }

    // (arquivo baixado, posição no zip) de cada destino.
    let mut archives = Vec::new();
    let mut sources: Vec<(Option<(usize, usize)>, usize)> = Vec::new();
    let mut dests: Vec<String> = Vec::new();
    for (n, (asset, file)) in item.files.iter().zip(files).enumerate() {
        if asset.single {
            let dest = asset.map.first().and_then(|(_, d)| d.clone()).context("catálogo: arquivo sem destino")?;
            ensure!(safe(&dest), "catálogo: destino inválido {dest}");
            dests.push(native(&dest));
            sources.push((None, n));
            archives.push(Err(file));
            continue;
        }
        let mut zip = open_zip(file, &asset.inside)?;
        let mut names = Vec::with_capacity(zip.len());
        for i in 0..zip.len() {
            names.push(zip.by_index(i)?.name().to_owned());
        }
        for (i, dest) in destinations(&names, &asset.map, item.special == "coop")? {
            if !dests.iter().any(|d| d.eq_ignore_ascii_case(&dest)) {
                dests.push(dest);
                sources.push((Some((n, i)), n));
            }
        }
        archives.push(Ok(zip));
    }
    ensure!(!dests.is_empty(), "o zip de {} não tem os arquivos esperados: não instalado", item.name);

    // As configurações que o Sherex ajusta; a que o mod não traz nasce só com elas.
    let mut presets = item.preset.clone();
    if item.special == "s21" {
        presets.push(("mods/s21carloader/s21carloader.ini".into(), String::new(), "game".into(), game.display().to_string()));
    }
    let shipped = dests.len();
    for (file, ..) in &presets {
        let dest = native(file);
        if !dests.iter().any(|d| d.eq_ignore_ascii_case(&dest)) {
            dests.push(dest);
        }
    }
    if let Some(before) = &before {
        mods::remove(root, &before.id)?;
    }
    let read = |i: usize| -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        if i < shipped {
            match (&sources[i], &mut archives[sources[i].1]) {
                ((Some((_, at)), _), Ok(zip)) => {
                    zip.by_index(*at)?.read_to_end(&mut bytes)?;
                }
                (_, Err(file)) => {
                    file.read_to_end(&mut bytes)?;
                }
                _ => bail!("catálogo: arquivo trocado"),
            }
        }
        let own: Vec<_> = presets.iter().filter(|(f, ..)| native(f).eq_ignore_ascii_case(&dests[i])).collect();
        if !own.is_empty() {
            let mut text = String::from_utf8_lossy(&bytes).into_owned();
            for (_, section, key, value) in own {
                text = ini_set(&text, section, key, value);
            }
            bytes = text.into_bytes();
        }
        Ok(bytes)
    };
    if item.special == "coop" {
        return put_coop(root, &dests, read);
    }
    let done = mods::install_store(root, &item.name, &item.id, &item.version, &dests, read)?;
    for (rel, bytes) in changed {
        if root.join(&rel).is_file() {
            fs::write(root.join(&rel), bytes)?;
        }
    }
    // Estava desligado: a versão nova também fica.
    if before.is_some_and(|b| !b.enabled) {
        mods::set_enabled(root, &format!("m:{}", item.name), false)?;
    }
    Ok(done.message)
}

/// O co-op: a pasta `coop\` do pacote, que o motor abre com a opção "Co-op local" ligada. Por cima da que houver.
fn put_coop(root: &Path, dests: &[String], mut read: impl FnMut(usize) -> Result<Vec<u8>>) -> Result<String> {
    // O arquivo que diz "o co-op está aqui" por último.
    let mut order: Vec<usize> = (0..dests.len()).collect();
    order.sort_by_key(|&i| dests[i].to_ascii_lowercase().ends_with("shvi_core.dll"));
    for i in order {
        let at = root.join(&dests[i]);
        at.parent().map_or(Ok(()), fs::create_dir_all)?;
        fs::write(&at, read(i)?).with_context(|| format!("gravar {}", at.display()))?;
    }
    Ok(format!("instalado: {} arquivo(s)", dests.len()))
}

/// Tira o co-op baixado (a pasta `coop\`).
pub fn remove_coop(root: &Path) -> Result<()> {
    ensure!(!modclean::game_open(root), "feche o jogo antes de remover um mod");
    let dir = root.join("coop");
    if dir.join("shvi").is_dir() {
        fs::remove_dir_all(&dir).context("apagar a pasta coop")?;
    }
    Ok(())
}

/// As marcas reais dos carros: o programa do autor (código aberto, conferido pelo SHA-256) lê o jogo do jogador, sem
/// mudar nada nele, e monta `logos.pak` e `carswap.dll` na pasta `mods`. Leva alguns minutos e pede 3 GB livres.
fn run_logos(root: &Path, game: &Path, item: &Mod, file: fs::File, report: Report) -> Result<String> {
    ensure!(game.is_dir(), "a pasta do jogo não está escolhida no launcher");
    let temp = tempfile::tempdir_in(root)?;
    zip::ZipArchive::new(file)?.extract(temp.path()).context("abrir o zip das marcas reais")?;
    let program = "logos-installeur.exe";
    let dir = std::iter::once(temp.path().to_owned())
        .chain(fs::read_dir(temp.path())?.flatten().map(|e| e.path()))
        .find(|d| d.join(program).is_file())
        .context("o zip das marcas reais não tem o programa esperado")?;
    let mods_dir = root.join("mods");
    fs::create_dir_all(&mods_dir)?;
    let before: std::collections::HashSet<String> = tree(root, "mods").into_iter().collect();
    report(Progress { id: item.id.clone(), stage: "build", bytes: 0, total: 0 });
    let out = hidden(Command::new(dir.join(program)).current_dir(&dir).arg("--jeu").arg(game).arg("--mods").arg(&mods_dir).arg("--oui"))
        .output()
        .context("abrir o programa das marcas reais")?;
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.status.success() || !mods_dir.join("carswap.dll").is_file() {
        let why = text.lines().rev().find(|l| l.contains("ERR")).unwrap_or("o programa do autor não terminou");
        bail!("as marcas reais não foram montadas: {}", why.trim());
    }
    let files: Vec<String> = tree(root, "mods").into_iter().filter(|f| !before.contains(f)).collect();
    let count = files.len();
    mods::record(root, &item.name, &item.id, &item.version, files)?;
    Ok(format!("montado a partir do seu jogo: {count} arquivo(s)"))
}

/// Os arquivos sob `dir`, relativos a `root`.
fn tree(root: &Path, dir: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut open = vec![dir.to_owned()];
    while let Some(dir) = open.pop() {
        for entry in fs::read_dir(root.join(&dir)).into_iter().flatten().flatten() {
            let rel = format!("{dir}\\{}", entry.file_name().to_string_lossy());
            match entry.file_type() {
                Ok(t) if t.is_dir() => open.push(rel),
                Ok(t) if t.is_file() => out.push(rel),
                _ => {}
            }
        }
    }
    out
}

/// Sem janela de console.
fn hidden(command: &mut Command) -> &mut Command {
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(command, 0x0800_0000);
    command
}

/// Baixa o save `id` da história e o põe no lugar do atual, que vai antes para a biblioteca.
pub fn install_save(base: &Path, data_dir: &Path, id: &str, report: Report) -> Result<saves::Used> {
    let _one = BUSY.try_lock().ok().context("espere a outra instalação terminar")?;
    let point = catalog().saves.iter().find(|s| s.id == id).context("save desconhecido")?;
    let pack = catalog().packs.get(&point.pack).context("catálogo: pacote de save desconhecido")?;
    fs::create_dir_all(base)?;
    let file = fetch(base, id, pack, report)?;
    report(Progress { id: id.into(), stage: "install", bytes: 0, total: 0 });
    let temp: tempfile::TempDir = tempfile::tempdir_in(base)?;
    zip::ZipArchive::new(file)?.extract(temp.path()).context("abrir o pacote do save")?;
    saves::use_point(temp.path(), &format!("SARC{}", point.slot), id, data_dir, base)
}

/// A pasta do jogo escolhida, sem a barra do fim (o programa das marcas lê `...\"` como aspas).
pub fn game_folder(dir: &Path) -> PathBuf {
    PathBuf::from(dir.to_string_lossy().trim_end_matches(['\\', '/']))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet() -> impl FnMut(Progress) {
        |_| {}
    }

    #[test]
    fn the_catalogue_is_whole() {
        let all = catalog();
        assert!(all.mods.len() > 150 && all.saves.len() >= 20);
        let ids: std::collections::HashSet<&str> = all.mods.iter().map(|m| m.id.as_str()).collect();
        assert_eq!(ids.len(), all.mods.len(), "ids repetidos");
        for m in &all.mods {
            assert!(m.needs.iter().all(|n| ids.contains(n.as_str())), "{}", m.id);
            if !m.blocked.is_empty() {
                assert!(m.files.is_empty(), "{}", m.id);
                continue;
            }
            if !m.page.is_empty() {
                assert!(m.files.is_empty() && !m.main.is_empty() && page(&m.id).unwrap() == m.page, "{}", m.id);
                continue;
            }
            assert!(!m.files.is_empty() && !m.main.is_empty(), "{}", m.id);
            for f in &m.files {
                assert!(allowed(&f.url) && f.sha256.len() == 64 && f.size > 0, "{} {}", m.id, f.name);
                for dest in f.map.iter().filter_map(|(_, d)| d.as_ref()) {
                    let at = if dest.ends_with('/') { format!("{dest}x") } else { dest.clone() };
                    assert!(safe(&at), "{} {dest}", m.id);
                }
            }
            for (file, .., value) in &m.preset {
                assert!(safe(file), "{} {file}", m.id);
                let v = value.trim().to_ascii_uppercase();
                let function = v.strip_prefix('F').is_some_and(|n| n.parse::<u32>().is_ok()) || (112..=123).any(|k| v == k.to_string());
                assert!(!function && !v.contains("NUM"), "{}: tecla {value}", m.id);
            }
        }
        for s in &all.saves {
            assert!(all.packs.contains_key(&s.pack) && s.slot.len() == 4, "{}", s.id);
        }
        assert!(all.packs.values().all(|p| allowed(&p.url) && p.sha256.len() == 64));
        let shown = listing();
        assert!(shown["mods"][0]["size"].as_u64().unwrap() > 0 && shown["mods"][0].get("files").is_none());
    }

    #[test]
    fn only_github_over_https() {
        assert!(allowed("https://github.com/a/b/releases/download/1/x.zip"));
        for url in ["http://github.com/x", "https://github.com.evil.net/x", "https://evil.net/github.com/", "https://github.com@evil.net/x"] {
            assert!(!allowed(url), "{url}");
        }
    }

    #[test]
    fn installers_texts_and_the_hooks_stay_out() {
        for out in [
            "Install.cmd", "a/README.md", "a/readme.txt", "LICENSE", "x/licenses/foo.txt", "mods/ViceHook.dll", "bin/xinput1_4.dll",
            "Setup-1.2.exe", "src/main.cpp", "third_party.txt", "ImGui-LICENSE.txt",
        ] {
            assert!(skipped(out), "{out}");
        }
        for kept in ["mods/Foo.asi", "mods/Foo/readme_pages.json", "scripts/licenses.luau", "plugins/x/converter.exe", "mods/x/list.txt"] {
            assert!(!skipped(kept), "{kept}");
        }
    }

    #[test]
    fn the_map_sends_each_file_to_its_folder() {
        let names: Vec<String> = ["Pack-1/files/plugins/A.asi", "Pack-1\\files\\scripts\\a\\main.lua", "Pack-1/README.md", "Pack-1/other.txt", "Pack-1/files/"]
            .map(String::from)
            .into();
        let map = [("*/files/plugins/".to_string(), Some("mods/".to_string())), ("Pack-1/files/scripts/".into(), Some("mods/scripts/".into()))];
        let got = destinations(&names, &map, false).unwrap();
        assert_eq!(got, [(0, "mods\\A.asi".to_string()), (1, "mods\\scripts\\a\\main.lua".to_string())]);
        let out = destinations(&["m/../../vodka.exe".to_string()], &[("m/".into(), Some("mods/".into()))], false);
        assert!(out.is_err());
    }

    /// O mesmo que o gerador do catálogo decidiu para cada zip: `python -I montar-loja-de-mods.py --destinos`, depois
    /// `SHEREX_DESTINOS=<ferramentas>\loja-de-mods\destinos.json cargo test the_zips_go -- --ignored`.
    #[test]
    #[ignore = "precisa do destinos.json do gerador"]
    fn the_zips_go_where_the_generator_said() {
        let text = fs::read_to_string(std::env::var("SHEREX_DESTINOS").unwrap()).unwrap();
        let all: serde_json::Value = serde_json::from_str(&text).unwrap();
        let mut checked = 0;
        for (id, want) in all.as_object().unwrap() {
            let list = |k: &str| -> Vec<String> { want[k].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_owned()).collect() };
            let mut got: Vec<String> =
                destinations(&list("entradas"), &find(id).unwrap().files[0].map, false).unwrap().into_iter().map(|(_, d)| d.replace('\\', "/")).collect();
            let mut want = list("destinos");
            got.sort();
            want.sort();
            assert_eq!(got, want, "{id}");
            checked += 1;
        }
        println!("{checked} zips iguais");
        assert!(checked > 100);
    }

    #[test]
    fn a_key_is_set_in_its_section_and_the_rest_stays() {
        let text = "; menu\r\n[Keys]\r\nMenuKey = F5 ; abre\r\nOther=1\r\n[Hud]\r\nMenuKey=2\r\n";
        let set = ini_set(text, "keys", "menukey", "85");
        assert_eq!(set, "; menu\r\n[Keys]\r\nMenuKey = 85 ; abre\r\nOther=1\r\n[Hud]\r\nMenuKey=2\r\n");
        assert_eq!(ini_set("a=1\n;b=2\n", "", "b", "3"), "b = 3\na=1\n;b=2\n");
        assert_eq!(ini_set("", "x3gps", "open_key", "79"), "[x3gps]\r\nopen_key = 79\r\n");
        assert_eq!(ini_set("[A]\nk=1", "B", "j", "2"), "[A]\nk=1\n\n[B]\nj = 2\n");
        assert_eq!(ini_set("[A]\n[B]\nk=1\n", "A", "k", "2"), "[A]\nk = 2\n[B]\nk=1\n");
    }

    /// Um mod de mentira posto em `mods-baixados`, com o SHA-256 certo no "catálogo" da vez.
    fn asset(root: &Path, name: &str, files: &[(&str, &str)], map: &[(&str, Option<&str>)]) -> Asset {
        let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (path, text) in files {
            zip.start_file(*path, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        let bytes = zip.finish().unwrap().into_inner();
        fs::create_dir_all(root.join(LOCAL)).unwrap();
        fs::write(root.join(LOCAL).join(name), &bytes).unwrap();
        Asset {
            name: name.into(),
            size: bytes.len() as u64,
            sha256: sha_of(&bytes[..]).unwrap().1,
            url: "https://example.invalid/x".into(),
            map: map.iter().map(|(a, b)| (a.to_string(), b.map(str::to_owned))).collect(),
            single: false, inside: String::new(),
        }
    }

    fn made(id: &str, version: &str, files: Vec<Asset>, main: &str) -> Mod {
        Mod {
            id: id.into(), name: id.into(), version: version.into(), blocked: String::new(), needs: vec![], special: String::new(),
            preset: vec![], files, main: vec![main.into()], page: String::new(),
        }
    }

    #[test]
    fn install_update_and_reset_of_a_store_mod() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir_all(root.join("mods")).unwrap();
        let map = [("mods/", Some("mods/"))];
        let one_zip = asset(root, "gps-1.zip", &[("mods/Rota.asi", "1"), ("mods/Rota.ini", "[k]\nkey=F5\nsize=1\n"), ("Install.bat", "x")], &map);
        let mut item = made("gps", "1", vec![one_zip], "mods/Rota.asi");
        item.preset = vec![("mods/Rota.ini".into(), "k".into(), "key".into(), "L".into()), ("mods/New.ini".into(), String::new(), "a".into(), "b".into())];
        one(root, root, &item, &mut quiet()).unwrap();
        let ini = || fs::read_to_string(root.join("mods/Rota.ini")).unwrap();
        assert_eq!(ini(), "[k]\nkey=L\nsize=1\n");
        assert_eq!(fs::read_to_string(root.join("mods/New.ini")).unwrap(), "a = b\r\n");
        assert!(!root.join("Install.bat").exists() && !root.join("mods/Install.bat").exists());
        let state = mods::list(root).unwrap();
        let here = mods::here(root, &state, "gps", &["mods\\Rota.asi".into()]).unwrap();
        assert_eq!((here.id.as_str(), here.enabled, here.version.as_str()), ("m:gps", true, "1"));

        // O reset devolve o que veio, já com a tecla do Sherex; a cópia guarda o que o jogador tinha.
        fs::write(root.join("mods/Rota.ini"), "[k]\nkey=L\nsize=9\n").unwrap();
        fs::write(root.join("mods/Rota-state.json"), "{}").unwrap();
        let reset = modclean::reset_one(root, "m:gps", "agora").unwrap();
        assert_eq!(ini(), "[k]\nkey=L\nsize=1\n");
        assert!(!root.join("mods/Rota-state.json").exists() && reset.copy.is_some());

        // Outro mod com o mesmo nome de arquivo não entra por cima.
        let clash = asset(root, "outro.zip", &[("mods/Rota.asi", "outro")], &map);
        assert!(one(root, root, &made("outro", "1", vec![clash], "mods/Rota.asi"), &mut quiet()).is_err());
        assert_eq!(fs::read_to_string(root.join("mods/Rota.asi")).unwrap(), "1");

        mods::remove(root, "m:gps").unwrap();
        assert!(!root.join("mods/Rota.asi").exists() && !root.join("mods/New.ini").exists());
    }

    #[test]
    fn a_file_that_does_not_match_the_catalogue_is_not_installed() {
        let temp = tempfile::tempdir().unwrap();
        let mut bad = asset(temp.path(), "a.zip", &[("mods/A.asi", "1")], &[("mods/", Some("mods/"))]);
        bad.sha256 = "0".repeat(64);
        // O local não confere e o endereço não é do GitHub: nada entra.
        assert!(one(temp.path(), temp.path(), &made("a", "1", vec![bad], "mods/A.asi"), &mut quiet()).is_err());
        assert!(!temp.path().join("mods").exists());
    }

    #[test]
    fn the_files_held_in_the_authors_installer_are_read_without_running_it() {
        let zipped = |files: &[(&str, &[u8])]| {
            let mut zip = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
            for (name, bytes) in files {
                zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
                zip.write_all(bytes).unwrap();
            }
            zip.finish().unwrap().into_inner()
        };
        let held = zipped(&[("Mod.dll", b"dll"), ("leia.ini", b"[Keyboard]")]);
        // Um .exe: código antes, o zip no meio e mais coisa depois, até uma marca de fim solta.
        let exe = [b"MZ codigo PK\x05\x06 solto".as_slice(), &held, b"recursos PK\x05\x06 0123456789abcdefgh"].concat();
        assert_eq!(held_zip(&exe).map(|r| exe[r].to_vec()), Some(held));
        assert!(held_zip(b"MZ sem nada").is_none());

        let mut file = tempfile::tempfile().unwrap();
        file.write_all(&zipped(&[("Setup.exe", &exe)])).unwrap();
        let mut zip = open_zip(file.try_clone().unwrap(), "Setup.exe").unwrap();
        let mut text = String::new();
        zip.by_name("Mod.dll").unwrap().read_to_string(&mut text).unwrap();
        assert_eq!((zip.len(), text.as_str()), (2, "dll"));
        assert!(open_zip(file, "Outro.exe").is_err());
    }

    /// Instala de verdade tudo o que está em `mods-baixados` de uma cópia do pacote: `SHEREX_STORE_COPY=<pasta>`.
    #[test]
    #[ignore = "precisa de uma cópia do pacote com mods-baixados"]
    fn the_downloaded_ones_install_turn_off_and_leave() {
        let root = PathBuf::from(std::env::var_os("SHEREX_STORE_COPY").unwrap());
        // O caderno da loja nasce na primeira instalação e fica.
        let ledger = root.join("mods").join("sherex-mods.json");
        if !ledger.is_file() {
            fs::write(&ledger, "{}").unwrap();
        }
        for item in &catalog().mods {
            if item.files.is_empty() || !item.files.iter().all(|f| root.join(LOCAL).join(&f.name).is_file()) || item.special == "logos" {
                continue;
            }
            let had = tree(&root, "mods").len() + tree(&root, "plugins").len() + tree(&root, "scripts").len();
            println!("{}: {}", item.id, one(&root, &root, item, &mut quiet()).unwrap());
            let here = installed(&root).unwrap().remove(&item.id).expect("instalado");
            if item.special != "coop" {
                mods::set_enabled(&root, &here.id, false).unwrap();
                assert!(!installed(&root).unwrap()[&item.id].enabled);
                mods::set_enabled(&root, &here.id, true).unwrap();
                mods::remove(&root, &here.id).unwrap();
            }
            assert_eq!(had, tree(&root, "mods").len() + tree(&root, "plugins").len() + tree(&root, "scripts").len(), "{}", item.id);
        }
    }
}
