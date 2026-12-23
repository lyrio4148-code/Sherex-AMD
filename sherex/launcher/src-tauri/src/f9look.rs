//! O visual do launcher no F9 e no F10 (tema, cores em movimento, brilho e cantos), num arquivo que o motor relê com o jogo
//! aberto: `overlay-look.txt`, na pasta de dados. A 1ª linha é o tema, que sai da configuração; a 2ª é a aparência, que
//! vive na página (`src/aparencia.ts`) e só chega aqui pelo comando `overlay_look`. Do outro lado: `overlay/look.rs` em
//! `larp-gpu` e `look.rs` em `larp-overlay`. Motor antigo ignora o arquivo e segue só com o tema da abertura.

use std::{fs, path::{Path, PathBuf}};

use anyhow::{Result, ensure};
use serde::Deserialize;

use crate::{config::Config, process::overlay_theme_env, settings};

const FILE: &str = "overlay-look.txt";

/// A aparência como a página a manda. `on` desligado: o F9 e o F10 ficam só com o tema, como antes de existir isto.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Look {
    pub on: bool,
    /// As cores por onde ela anda (menos de duas: parada).
    pub colours: Vec<String>,
    /// Segundos em cada cor, já com a velocidade escolhida, e a parte deles em que ela fica parada.
    pub beat: f64,
    pub hold: f64,
    pub glow: String,
    pub corners: String,
}

impl Look {
    fn line(&self) -> Result<String> {
        if !self.on {
            return Ok(String::new());
        }
        ensure!(matches!(self.glow.as_str(), "strong" | "soft" | "off"), "Unknown glow");
        ensure!(matches!(self.corners.as_str(), "round" | "square"), "Unknown corners");
        ensure!(self.beat.is_finite() && self.hold.is_finite() && self.colours.len() <= 12, "Invalid moving colours");
        let colour = |c: &String| c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit());
        ensure!(self.colours.iter().all(colour), "Invalid moving colours");
        let mut line = format!("glow={};corners={}", self.glow, self.corners);
        if self.colours.len() >= 2 {
            line += &format!(";move={};beat={:.3};hold={:.3}", self.colours.join(","), self.beat, self.hold);
        }
        Ok(line)
    }
}

fn path(config: &Config) -> Option<PathBuf> {
    let dir = &config.paths.data_dir;
    (!dir.as_os_str().is_empty() && dir.is_dir()).then(|| dir.join(FILE))
}

/// Grava o tema de agora com a aparência dada, ou com a que já estava no arquivo.
fn write(config: &Config, path: &Path, look: Option<&Look>) -> Result<()> {
    let old = fs::read_to_string(path).unwrap_or_default();
    let line = match look {
        Some(look) => look.line()?,
        None => old.lines().nth(1).unwrap_or_default().to_owned(),
    };
    let new = format!("{}\n{line}\n", overlay_theme_env(&config.theme));
    if new == old {
        return Ok(());
    }
    // O motor pode estar lendo bem na hora: uma segunda tentativa resolve.
    settings::atomic_write(path, new.as_bytes()).or_else(|_| {
        std::thread::sleep(std::time::Duration::from_millis(60));
        settings::atomic_write(path, new.as_bytes())
    })
}

/// Do comando da página: a aparência mudou.
pub fn save(config: &Config, look: &Look) -> Result<()> {
    path(config).map_or(Ok(()), |path| write(config, &path, Some(look)))
}

/// A configuração foi gravada: o tema pode ter mudado.
pub fn theme_saved(config: &Config) {
    if let Some(path) = path(config) {
        let _ = write(config, &path, None);
    }
}

/// `LARP_OVERLAY_THEME` para o jogo que vai abrir: o tema e, no fim, o arquivo a reler. Vai na mesma variável porque uma
/// nova faria os motores que não a conhecem refazer a lista de pipelines.
pub fn for_the_game(config: &Config) -> String {
    let theme = overlay_theme_env(&config.theme);
    theme_saved(config);
    match path(config) {
        Some(path) => format!("{theme};file={}", path.display()),
        None => theme,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look() -> Look {
        serde_json::from_str(
            r##"{"on":true,"colours":["#ff2b3d","#2f6bff"],"beat":0.8,"hold":0.6,"glow":"soft","corners":"round"}"##,
        )
        .unwrap()
    }

    #[test]
    fn the_look_and_the_theme_change_one_without_the_other() {
        let dir = tempfile::tempdir().unwrap();
        let mut config = Config::default();
        config.paths.data_dir = dir.path().to_path_buf();
        let read = || fs::read_to_string(dir.path().join(FILE)).unwrap();

        let env = for_the_game(&config);
        assert_eq!(env, format!("ember;file={}", dir.path().join(FILE).display()));
        assert_eq!(read(), "ember\n\n", "sem aparência ainda: só o tema");

        save(&config, &look()).unwrap();
        let line = "glow=soft;corners=round;move=#ff2b3d,#2f6bff;beat=0.800;hold=0.600";
        assert_eq!(read(), format!("ember\n{line}\n"));

        config.theme.colors.insert("accent".into(), "#22d3ee".into());
        theme_saved(&config);
        assert_eq!(read(), format!("ember;accent=#22d3ee\n{line}\n"), "o tema troca e a aparência fica");

        save(&config, &Look { colours: vec![], ..look() }).unwrap();
        assert_eq!(read(), "ember;accent=#22d3ee\nglow=soft;corners=round\n", "cor parada: só o brilho");
        save(&config, &Look { on: false, ..look() }).unwrap();
        assert_eq!(read(), "ember;accent=#22d3ee\n\n", "desligado: o F9 de antes");
    }

    #[test]
    fn only_colours_and_known_words_reach_the_file() {
        let bad = [
            Look { colours: vec!["#ff2b3d;file=x".into(), "#2f6bff".into()], ..look() },
            Look { colours: vec!["#fff".into(), "#2f6bff".into()], ..look() },
            Look { glow: "soft\nember".into(), ..look() },
            Look { corners: "x".into(), ..look() },
            Look { beat: f64::NAN, ..look() },
        ];
        for look in bad {
            assert!(look.line().is_err(), "{look:?}");
        }
    }

    #[test]
    fn without_a_data_folder_the_game_still_gets_the_theme() {
        let mut config = Config::default();
        config.paths.data_dir = PathBuf::from("Z:/nao/existe");
        assert_eq!(for_the_game(&config), "ember");
        assert!(save(&config, &look()).is_ok());
    }
}
