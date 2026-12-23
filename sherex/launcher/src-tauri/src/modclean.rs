//! Sherex AMD 2.7.28 (21/12/2026): o cache dos mods e o Kerosene que começa limpo.
//!
//! O usuário: "começou a bugar porque o Kerosene salva sessão (peguei uns companheiros que ficaram uns 4 saves diferentes
//! me seguindo); deixa ele em português e sem salvar; os outros podem salvar, mas com uma opção no launcher para limpar".
//!
//! [`kerosene_fresh`] (opção `keroseneFresh`, ligada por padrão, a cada abertura do jogo): tira da pasta `mods\Kerosene`
//! tudo o que ele guarda de uma sessão para a outra (as opções lembradas, os guarda-costas e o resto do `state.ini`, as
//! roupas e os personagens salvos, o corpo, os carros e armas salvos, as cópias do Reset em `backup\`) e escreve um
//! `settings.ini` novo em português (`language=pt-BR`) sem lembrar opções (`remember_options=0`). Fica a proteção do
//! personagem (`restore_point.ini`: "Restaurar personagem (Failsafe)" no menu devolve o Jason e a Lucia) e o que vem
//! com ele (addons, temas, idiomas, fontes, listas).
//!
//! [`reset`] (botão "Resetar os mods" na aba Mods; 22/12, o usuário: "o limpar cache não funciona direito, o certo seria
//! resetar tudo como se fosse um mod recém-instalado"; até ali o botão deixava o progresso): cada mod volta a como
//! estava logo depois de instalado. Saem o cache e os logs, e saem também as configurações e o progresso (o negócio do
//! mod da droga em `scripts\.data`, as casas do Vice Living, a carreira do FightClub, o que o ExtendedShops guardou), o
//! Kerosene inteiro com a proteção do personagem (ele tira outra na próxima partida) e as configurações do VISE e da
//! rádio, que voltam às do pacote. As configurações e o progresso não são apagados: vão para
//! `mods-copias-do-reset\<data>`, com os mesmos caminhos, para quem se arrepender. Ficam os mods instalados (ligados ou
//! desligados como estavam) e o que é do jogador, não do mod: as músicas da pasta e os links da rádio. O save do jogo
//! não é tocado.

use std::{fs, path::Path};

use anyhow::{Result, bail};
use serde::Serialize;

use crate::{cleanup::Report, mods};

/// A pasta de dados do Kerosene ao lado do vodka.exe.
const KEROSENE: &str = "mods/Kerosene";

/// O que o Kerosene guarda de uma sessão para a outra (arquivos da pasta dele; o `ref-kerosene-014`, `src/*.cpp`).
const KEROSENE_FILES: &[&str] = &[
    "settings.ini",
    "state.ini",
    "training.ini",
    "bodyshape.ini",
    "body_layers.ini",
    "drivetrain.ini",
    "drivetrain_vehicles.ini",
    "outfits.ini",
    "wear_look.ini",
    "saved_npcs.ini",
    "saved_character_looks.ini",
    "vehicles_saved.ini",
    "weapons_saved.ini",
    "spawn_by_hash.ini",
    "sandbox_state.ini",
    "minimap_blips.txt",
];

/// Pastas inteiras do que ele guarda: as cópias do Reset e o que se exportou do estúdio de temas.
const KEROSENE_DIRS: &[&str] = &["backup", "exports"];

/// O `settings.ini` com que ele recomeça (o resto ele põe no padrão dele).
const KEROSENE_SETTINGS: &str = "# Kerosene settings (Sherex: o launcher recomeca o Kerosene limpo a cada abertura do jogo:\n\
# em portugues e sem lembrar opcoes nem a sessao passada. Desligue em Configuracoes > Mods para ele voltar a guardar.)\n\
language=pt-BR\n\
remember_options=0\n";

/// Pastas cujo conteúdo é cache dos mods (tudo dentro delas sai; a pasta fica).
const CACHE_DIRS: &[&str] = &[
    "plugins/lafy-custom-radio/cache",
    "plugins/ExtendedShops/cache",
    "plugins/ExtendedShops/logs",
    "plugins/ExtendedShops/reports",
    "scripts/phone_kit/frames",
];

/// Arquivos soltos que são cache ou log dos mods.
const CACHE_FILES: &[&str] = &[
    "vise.log",
    "phone_kit_host.log",
    "plugins/lafy-custom-radio/radio.log",
    "plugins/lafy-custom-radio/loudness.txt",
    "plugins/ExtendedShops/ExtendedShops.log",
    "plugins/ExtendedShops/ExtendedShops.previous.log",
    "mods/ViceConsole.log",
    "mods/ViceHook.log",
    "mods/ViceHook-crash.txt",
    "mods/fightclub-session.tmp",
    "mods/ViceLiving/phone/requests.txt",
    "mods/ViceLiving/phone/results.json",
    "scripts/phone_kit/vice-living/results.json",
];

fn size_of(path: &Path) -> u64 {
    if path.is_dir() {
        fs::read_dir(path)
            .map(|it| it.filter_map(|e| e.ok()).map(|e| size_of(&e.path())).sum())
            .unwrap_or(0)
    } else {
        fs::metadata(path).map(|m| m.len()).unwrap_or(0)
    }
}

fn remove(path: &Path, report: &mut Report) {
    if !path.exists() {
        return;
    }
    let bytes = size_of(path);
    let done = if path.is_dir() { fs::remove_dir_all(path) } else { fs::remove_file(path) };
    match done {
        Ok(()) => {
            report.freed += bytes;
            report.removed.push(path.display().to_string());
        }
        Err(error) => report.failed.push(format!("{}: {error}", path.display())),
    }
}

/// Tira tudo o que está dentro de `dir` (a pasta fica).
fn empty(dir: &Path, report: &mut Report) {
    let Ok(items) = fs::read_dir(dir) else { return };
    for item in items.filter_map(|e| e.ok()) {
        remove(&item.path(), report);
    }
}

fn kerosene_into(root: &Path, report: &mut Report) -> bool {
    let dir = root.join(KEROSENE);
    if !dir.is_dir() {
        return false;
    }
    for name in KEROSENE_FILES {
        remove(&dir.join(name), report);
    }
    for name in KEROSENE_DIRS {
        remove(&dir.join(name), report);
    }
    // O que cada addon pediu para guardar (`addons\<addon>\values.ini`); o addon fica.
    if let Ok(addons) = fs::read_dir(dir.join("addons")) {
        for addon in addons.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()) {
            remove(&addon.join("values.ini"), report);
        }
    }
    if let Err(error) = fs::write(dir.join("settings.ini"), KEROSENE_SETTINGS) {
        report.failed.push(format!("{}: {error}", dir.join("settings.ini").display()));
    }
    true
}

/// O Kerosene recomeça limpo (em português, sem lembrar nada da sessão passada). `None` sem o Kerosene na pasta.
pub fn kerosene_fresh(root: &Path) -> Option<String> {
    let mut report = Report::default();
    if !kerosene_into(root, &mut report) {
        return None;
    }
    if !report.failed.is_empty() {
        return Some(format!(
            "Kerosene: não deu para recomeçar limpo (feche o jogo e abra de novo): {}",
            report.failed.join("; ")
        ));
    }
    Some(
        "Kerosene: começou limpo (em português, sem lembrar opções, guarda-costas nem a sessão passada; a proteção do \
         personagem fica)."
            .into(),
    )
}

/// Onde o reset guarda as configurações e o progresso que tirou, uma pasta por vez.
const COPIES: &str = "mods-copias-do-reset";

/// O que os mods conhecidos escrevem, também para os instalados à mão ([`mods::written_since`] só conhece os da aba
/// Mods). Pastas saem inteiras.
const WRITTEN: &[&str] = &[
    "scripts/.data",
    "scripts/phone_kit/vice-living",
    "mods/ViceLiving/homes.ini",
    "mods/ViceLiving/wardrobe.ini",
    "mods/ViceLiving/phone/catalog.json",
    "mods/ViceLiving/phone/clothes.json",
    "mods/fightclub-state.ini",
    "plugins/ExtendedShops/ExtendedShops.ini",
    "plugins/ExtendedShops/data",
    "plugins/ExtendedShops/converter/last_body.txt",
    "plugins/lafy-custom-radio/state.ini",
    "plugins/lafy-custom-radio/cover.img",
];

/// As configurações que o pacote traz em `lafy\` e que voltam a ser as dele.
const PACKAGE_SETTINGS: &[&str] =
    &["vise.ini", "plugins/vise-menu-settings.json", "plugins/lafy-custom-radio/radio.ini"];

#[derive(Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResetReport {
    /// O que saiu ou voltou ao original (caminhos).
    pub removed: Vec<String>,
    pub failed: Vec<String>,
    /// Bytes de cache e logs apagados.
    pub freed: u64,
    /// A pasta com a cópia das configurações e do progresso; `None` se não havia nada.
    pub copy: Option<String>,
}

/// Tira `rel` do lugar, guardando em `copy` com o mesmo caminho.
fn put_away(root: &Path, rel: &str, copy: &Path, report: &mut Report) {
    let from = root.join(rel);
    if !from.exists() {
        return;
    }
    let to = copy.join(rel);
    // Uma pasta de que já foi alguma coisa para a cópia: vai o que sobrou nela.
    if from.is_dir() && to.is_dir() {
        for item in fs::read_dir(&from).into_iter().flatten().flatten() {
            put_away(root, &format!("{rel}/{}", item.file_name().to_string_lossy()), copy, report);
        }
        let _ = fs::remove_dir(&from);
        return;
    }
    let moved = to.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::rename(&from, &to));
    match moved {
        Ok(()) => report.removed.push(from.display().to_string()),
        Err(error) => report.failed.push(format!("{}: {error}", from.display())),
    }
}

/// Põe de volta o original de `rel`, se o que está lá é outro (que vai para a cópia).
fn give_back(root: &Path, original: &Path, rel: &str, copy: &Path, report: &mut Report) {
    let at = root.join(rel);
    let Ok(bytes) = fs::read(original) else { return };
    if fs::read(&at).is_ok_and(|now| now == bytes) {
        return;
    }
    put_away(root, rel, copy, report);
    let written = at.parent().map_or(Ok(()), fs::create_dir_all).and_then(|()| fs::write(&at, bytes));
    if let Err(error) = written {
        report.failed.push(format!("{}: {error}", at.display()));
    }
}

/// Os originais das configurações dos mods instalados ([`mods::ORIGINALS`]), relativos à pasta deles.
fn originals(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let mut open = vec![String::new()];
    while let Some(dir) = open.pop() {
        for item in fs::read_dir(root.join(mods::ORIGINALS).join(&dir)).into_iter().flatten().flatten() {
            let name = item.file_name().to_string_lossy().into_owned();
            let rel = if dir.is_empty() { name } else { format!("{dir}/{name}") };
            match item.file_type() {
                Ok(t) if t.is_dir() => open.push(rel),
                Ok(t) if t.is_file() => found.push(rel),
                _ => {}
            }
        }
    }
    found
}

/// O jogo está aberto: o Windows não deixa escrever no exe de um programa que roda (erro 32).
pub(crate) fn game_open(root: &Path) -> bool {
    fs::OpenOptions::new().append(true).open(root.join("vodka.exe")).is_err_and(|e| e.raw_os_error() == Some(32))
}

/// O botão "Resetar os mods": cada mod como recém-instalado. `stamp` dá nome à pasta da cópia.
pub fn reset(root: &Path, stamp: &str) -> Result<ResetReport> {
    if game_open(root) {
        bail!("feche o jogo antes de resetar os mods (aberto, eles gravam tudo de novo ao sair)");
    }
    let mut report = Report::default();
    let copy = root.join(COPIES).join(stamp);
    for dir in CACHE_DIRS {
        empty(&root.join(dir), &mut report);
    }
    for file in CACHE_FILES {
        remove(&root.join(file), &mut report);
    }
    for rel in mods::written_since(root) {
        if rel.to_ascii_lowercase().ends_with(".log") {
            remove(&root.join(&rel), &mut report);
        } else {
            put_away(root, &rel.replace('\\', "/"), &copy, &mut report);
        }
    }
    for rel in WRITTEN {
        put_away(root, rel, &copy, &mut report);
    }
    // O Kerosene: tudo o que ele guarda vai para a cópia, e ele recomeça limpo, em português.
    for name in KEROSENE_FILES.iter().chain(KEROSENE_DIRS).chain(&["restore_point.ini"]) {
        put_away(root, &format!("{KEROSENE}/{name}"), &copy, &mut report);
    }
    kerosene_into(root, &mut report);
    for rel in PACKAGE_SETTINGS {
        give_back(root, &root.join("lafy").join(rel), rel, &copy, &mut report);
    }
    for rel in originals(root) {
        // O arquivo de um mod removido à mão não volta.
        if root.join(&rel).is_file() {
            give_back(root, &root.join(mods::ORIGINALS).join(&rel), &rel, &copy, &mut report);
        }
    }
    let copy = copy.is_dir().then(|| copy.display().to_string());
    Ok(ResetReport { removed: report.removed, failed: report.failed, freed: report.freed, copy })
}

/// O botão de resetar de um mod só (`id` como na aba Mods): as configurações dele voltam a ser as que vieram e o que ele
/// guardou vai para a cópia. Os outros mods não mudam.
pub fn reset_one(root: &Path, id: &str, stamp: &str) -> Result<ResetReport> {
    if game_open(root) {
        bail!("feche o jogo antes de resetar um mod (aberto, ele grava tudo de novo ao sair)");
    }
    let mut report = Report::default();
    let copy = root.join(COPIES).join(stamp);
    for rel in mods::written_by(root, Some(id)) {
        put_away(root, &rel.replace('\\', "/"), &copy, &mut report);
    }
    for rel in id.strip_prefix("m:").map(|name| mods::originals_of(root, name)).unwrap_or_default() {
        give_back(root, &root.join(mods::ORIGINALS).join(&rel), &rel, &copy, &mut report);
    }
    let copy = copy.is_dir().then(|| copy.display().to_string());
    Ok(ResetReport { removed: report.removed, failed: report.failed, freed: report.freed, copy })
}

/// O menu do VISE (F5) guarda os truques dele entre as partidas (`tuning`: munição infinita, nunca procurado, foco
/// infinito...). 22/12: o usuário ficou sem polícia e com munição infinita com o Kerosene já limpo; era daqui. Na mesma
/// opção do Kerosene, a cada abertura do jogo os truques saem; a aparência e as teclas do menu ficam.
pub fn vise_fresh(root: &Path) -> Option<String> {
    let path = root.join("plugins").join("vise-menu-settings.json");
    let text = fs::read_to_string(&path).ok()?;
    let mut json: serde_json::Value = serde_json::from_str(&text).ok()?;
    let tuning = json.as_object_mut()?.remove("tuning")?;
    let on = |key: &str| tuning.get(key).and_then(|v| v.as_bool()).unwrap_or(false);
    let cheats: Vec<&str> = [
        ("never_wanted", "nunca procurado"),
        ("infinite_ammo", "munição infinita"),
        ("infinite_focus", "foco infinito"),
        ("godmode", "invencível"),
        ("vehicle_godmode", "carro invencível"),
        ("super_jump", "superpulo"),
    ]
    .into_iter()
    .filter(|(key, _)| on(key))
    .map(|(_, name)| name)
    .collect();
    if let Err(error) = serde_json::to_string_pretty(&json).map_err(std::io::Error::from).and_then(|t| fs::write(&path, t)) {
        return Some(format!("Menu do VISE: não deu para limpar os truques guardados: {error}"));
    }
    (!cheats.is_empty()).then(|| format!("Menu do VISE: começou limpo (estava guardado: {}).", cheats.join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("sherex-modclean-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn put(root: &Path, rel: &str, text: &str) {
        let p = root.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, text).unwrap();
    }

    #[test]
    fn os_truques_guardados_do_menu_do_vise_saem_e_o_resto_fica() {
        let root = temp("vise");
        assert_eq!(vise_fresh(&root), None);
        let file = "plugins/vise-menu-settings.json";
        put(&root, file, r#"{"version":1,"ui":{"toggle_vk":116},"tuning":{"never_wanted":true,"infinite_ammo":true,"godmode":false}}"#);
        let note = vise_fresh(&root).unwrap();
        assert!(note.contains("nunca procurado") && note.contains("munição infinita") && !note.contains("invencível"), "{note}");
        let json: serde_json::Value = serde_json::from_str(&fs::read_to_string(root.join(file)).unwrap()).unwrap();
        assert!(json.get("tuning").is_none() && json["ui"]["toggle_vk"] == 116);
        assert_eq!(vise_fresh(&root), None, "já limpo");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn o_kerosene_recomeca_limpo_e_a_protecao_do_personagem_fica() {
        let root = temp("kerosene");
        put(&root, "mods/Kerosene/settings.ini", "language=en-US\nremember_options=1\nremember.god=1\n");
        put(&root, "mods/Kerosene/state.ini", "bodyguards=1,2,3\n");
        put(&root, "mods/Kerosene/outfits.ini", "x=1\n");
        put(&root, "mods/Kerosene/backup/reset-1/settings.ini", "x\n");
        put(&root, "mods/Kerosene/addons/meu/values.ini", "a=1\n");
        put(&root, "mods/Kerosene/addons/meu/meu.dll", "dll");
        put(&root, "mods/Kerosene/restore_point.ini", "lucia=...\n");
        put(&root, "mods/Kerosene/locales/pt-BR.ini", "x\n");
        put(&root, "mods/Kerosene/items.txt", "x\n");
        let note = kerosene_fresh(&root).unwrap();
        assert!(note.contains("começou limpo"), "{note}");
        let settings = fs::read_to_string(root.join("mods/Kerosene/settings.ini")).unwrap();
        assert!(settings.contains("language=pt-BR") && settings.contains("remember_options=0"));
        assert!(!settings.contains("remember.god"));
        for gone in ["state.ini", "outfits.ini", "backup", "addons/meu/values.ini"] {
            assert!(!root.join("mods/Kerosene").join(gone).exists(), "{gone} devia sair");
        }
        for kept in ["restore_point.ini", "addons/meu/meu.dll", "locales/pt-BR.ini", "items.txt"] {
            assert!(root.join("mods/Kerosene").join(kept).exists(), "{kept} devia ficar");
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn sem_kerosene_nada_acontece() {
        let root = temp("semkerosene");
        assert!(kerosene_fresh(&root).is_none());
        assert!(!root.join("mods/Kerosene").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn o_reset_deixa_cada_mod_como_recem_instalado_e_guarda_uma_copia() {
        let root = temp("reset");
        // Do jogador ou do mod instalado: fica.
        let kept = [
            "plugins/lafy-custom-radio/youtube.txt",
            "plugins/lafy-custom-radio/music/minha.mp3",
            "plugins/lafy-custom-radio/tools/yt-dlp.exe",
            "plugins/ExtendedShops.asi",
            "plugins/ExtendedShops/logo.png",
            "mods/.disabled/FightClub.asi",
            "mods/ViceLiving/homes.txt",
            "mods/Kerosene/items.txt",
            "scripts/drug_plug.luau",
        ];
        // Cache e logs: saem de vez.
        let gone = [
            "plugins/lafy-custom-radio/cache/abc.webm",
            "plugins/ExtendedShops/logs/archive/a.log",
            "plugins/ExtendedShops/cache/catalog.txt",
            "mods/fightclub-session.tmp",
            "vise.log",
        ];
        // Configuração e progresso: saem e ficam na cópia.
        let copied = [
            "plugins/ExtendedShops/ExtendedShops.ini",
            "plugins/ExtendedShops/data/KeptStyles.txt",
            "plugins/ExtendedShops/data/look.dds",
            "scripts/.data/drug_plug.json",
            "mods/ViceLiving/homes.ini",
            "mods/fightclub-state.ini",
            "mods/Kerosene/state.ini",
            "mods/Kerosene/restore_point.ini",
            "mods/Kerosene/backup/reset-1/settings.ini",
            "mods/Outro/progresso.json",
        ];
        for rel in kept.iter().chain(&gone).chain(&copied) {
            put(&root, rel, rel);
        }
        // Do pacote e do zip do mod: voltam ao original.
        put(&root, "lafy/plugins/lafy-custom-radio/radio.ini", "do pacote");
        put(&root, "plugins/lafy-custom-radio/radio.ini", "mexido");
        put(&root, "mods-originais/mods/Outro/config.ini", "do zip");
        put(&root, "mods/Outro/config.ini", "mexido");
        put(&root, "mods-originais/mods/Outro/ja-saiu.ini", "x");
        put(&root, "mods/Outro.asi", "asi");
        put(
            &root,
            "mods/sherex-mods.json",
            r#"{"Outro":{"kind":"vicehook","files":["mods\\Outro.asi","mods\\Outro\\config.ini"]},
                "Shops":{"kind":"vise","files":["plugins\\ExtendedShops.asi","plugins\\ExtendedShops\\logo.png"]}}"#,
        );
        let report = reset(&root, "20261222-1").unwrap();
        assert!(report.failed.is_empty(), "{:?}", report.failed);
        assert!(report.freed > 0);
        let copy = PathBuf::from(report.copy.clone().unwrap());
        for rel in kept {
            assert_eq!(fs::read_to_string(root.join(rel)).unwrap(), rel, "devia ficar");
        }
        for rel in gone {
            assert!(!root.join(rel).exists() && !copy.join(rel).exists(), "{rel} devia sair");
        }
        for rel in copied {
            assert!(!root.join(rel).exists(), "{rel} devia sair");
            assert_eq!(fs::read_to_string(copy.join(rel)).unwrap(), rel, "devia estar na cópia");
        }
        for (rel, now) in [("plugins/lafy-custom-radio/radio.ini", "do pacote"), ("mods/Outro/config.ini", "do zip")] {
            assert_eq!(fs::read_to_string(root.join(rel)).unwrap(), now);
            assert_eq!(fs::read_to_string(copy.join(rel)).unwrap(), "mexido");
        }
        assert!(!root.join("mods/Outro/ja-saiu.ini").exists());
        assert!(fs::read_to_string(root.join("mods/Kerosene/settings.ini")).unwrap().contains("language=pt-BR"));
        // De novo: nada mais a guardar além do Kerosene recém-escrito.
        let again = reset(&root, "20261222-2").unwrap();
        assert!(again.failed.is_empty() && again.freed == 0, "{again:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(windows)]
    #[test]
    fn com_o_jogo_aberto_o_reset_nao_mexe_em_nada() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = temp("aberto");
        put(&root, "vodka.exe", "exe");
        put(&root, "mods/fightclub-state.ini", "wins=4");
        // Um exe que roda só deixa os outros lerem.
        let running = fs::OpenOptions::new().read(true).share_mode(1).open(root.join("vodka.exe")).unwrap();
        assert!(reset(&root, "x").unwrap_err().to_string().contains("feche o jogo"));
        assert!(root.join("mods/fightclub-state.ini").exists());
        drop(running);
        assert!(reset(&root, "x").is_ok());
        assert!(!root.join("mods/fightclub-state.ini").exists());
        let _ = fs::remove_dir_all(&root);
    }
}
