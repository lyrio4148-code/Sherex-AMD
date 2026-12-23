//! SHEREXXX 3.0.28: "Playing Grand Theft Auto VI" on the player's own Discord while the game is open, "Powered by
//! SHEREXXX" under it (option `discordStatus`, on by default).
//!
//! Discord listens on a named pipe of this PC (`discord-ipc-0` to `9`) for exactly this: no DLL goes into the
//! game, no login, nothing leaves the PC from here. The name and the logo are those of Discord's own entry for
//! the game ([`GAME`]). Without Discord open nothing happens; opened later, it is found then. Closing the pipe
//! takes the status away, so a launcher or a game that dies leaves none behind.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::io::AsRawHandle;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::json;

/// "Grand Theft Auto VI" in Discord's public list of games.
const GAME: &str = "1445160676522856458";
const PIPE: &str = r"\\.\pipe\discord-ipc-";
const HELLO: u32 = 0;
const FRAME: u32 = 1;
const PING: u32 = 3;
const PONG: u32 = 4;

/// The status, for as long as this lives.
pub struct Presence(Arc<AtomicBool>);

impl Drop for Presence {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

pub fn start(game: u32) -> Presence {
    start_on(PIPE.into(), game)
}

fn start_on(pipe: String, game: u32) -> Presence {
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    thread::spawn(move || {
        let since = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let done = || stopped.load(Ordering::Relaxed);
        while !done() {
            if let Some(mut discord) = (0..10).find_map(|n| connect(&format!("{pipe}{n}")))
                && show(&mut discord, game, since).is_ok()
            {
                while !done() && answer(&mut discord).is_ok() {
                    thread::sleep(Duration::from_millis(500));
                }
            }
            // Discord closed, or was never open: it may be opened later.
            for _ in 0..40 {
                if done() {
                    return;
                }
                thread::sleep(Duration::from_millis(500));
            }
        }
    });
    Presence(stop)
}

/// An open pipe whose Discord knows the game.
fn connect(name: &str) -> Option<File> {
    let mut pipe = OpenOptions::new().read(true).write(true).open(name).ok()?;
    send(&mut pipe, HELLO, &json!({ "v": 1, "client_id": GAME })).ok()?;
    let (kind, _) = receive(&mut pipe, Duration::from_secs(5)).ok()?;
    (kind == FRAME).then_some(pipe)
}

fn show(pipe: &mut File, game: u32, since: u64) -> io::Result<()> {
    let activity = json!({
        "details": "Powered by SHEREXXX",
        "timestamps": { "start": since },
        "instance": false,
    });
    send(pipe, FRAME, &json!({ "cmd": "SET_ACTIVITY", "args": { "pid": game, "activity": activity }, "nonce": since.to_string() }))
}

/// Reads whatever Discord said (its pings want an answer); an error when it is gone.
fn answer(pipe: &mut File) -> io::Result<()> {
    while waiting(pipe)? > 0 {
        let (kind, body) = receive(pipe, Duration::from_secs(2))?;
        if kind == PING {
            send_bytes(pipe, PONG, &body)?;
        }
    }
    Ok(())
}

fn send(pipe: &mut File, kind: u32, body: &serde_json::Value) -> io::Result<()> {
    send_bytes(pipe, kind, body.to_string().as_bytes())
}

fn send_bytes(pipe: &mut File, kind: u32, body: &[u8]) -> io::Result<()> {
    let mut frame = Vec::with_capacity(8 + body.len());
    frame.extend(kind.to_le_bytes());
    frame.extend((body.len() as u32).to_le_bytes());
    frame.extend(body);
    pipe.write_all(&frame)
}

fn receive(pipe: &mut File, patience: Duration) -> io::Result<(u32, Vec<u8>)> {
    let until = Instant::now() + patience;
    let mut head = [0u8; 8];
    read_by(pipe, &mut head, until)?;
    let word = |at: usize| u32::from_le_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    let size = word(4) as usize;
    if size > 1 << 20 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let mut body = vec![0; size];
    read_by(pipe, &mut body, until)?;
    Ok((word(0), body))
}

/// Fills `into`, asking first how much is there: a read of an empty pipe would wait forever.
fn read_by(pipe: &mut File, into: &mut [u8], until: Instant) -> io::Result<()> {
    let mut have = 0;
    while have < into.len() {
        let there = waiting(pipe)? as usize;
        if there == 0 {
            if Instant::now() > until {
                return Err(io::ErrorKind::TimedOut.into());
            }
            thread::sleep(Duration::from_millis(20));
            continue;
        }
        let end = into.len().min(have + there);
        have += pipe.read(&mut into[have..end])?;
    }
    Ok(())
}

fn waiting(pipe: &File) -> io::Result<u32> {
    let mut there = 0;
    // SAFETY: the handle is this open file's, and `there` outlives the call.
    unsafe {
        windows::Win32::System::Pipes::PeekNamedPipe(
            windows::Win32::Foundation::HANDLE(pipe.as_raw_handle()),
            None,
            0,
            None,
            Some(&mut there),
            None,
        )
    }
    .map_err(io::Error::from)?;
    Ok(there)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::windows::io::FromRawHandle;
    use windows::Win32::Storage::FileSystem::PIPE_ACCESS_DUPLEX;
    use windows::Win32::System::Pipes::{CreateNamedPipeW, PIPE_TYPE_BYTE, PIPE_WAIT};
    use windows::core::HSTRING;

    /// A pretend Discord: what it hears from the launcher, and that the status ends with the game.
    #[test]
    fn discord_hears_the_game_and_forgets_it_when_it_closes() {
        let name = format!(r"\\.\pipe\sherex-teste-{}-", std::process::id());
        let pipe = unsafe {
            CreateNamedPipeW(&HSTRING::from(format!("{name}3")), PIPE_ACCESS_DUPLEX, PIPE_TYPE_BYTE | PIPE_WAIT, 1, 4096, 4096, 0, None)
        };
        assert!(!pipe.is_invalid());
        let mut discord = unsafe { File::from_raw_handle(pipe.0) };
        let presence = start_on(name, 4321);
        let long = Duration::from_secs(5);
        let asked = Instant::now();
        while waiting(&discord).is_err() {
            assert!(asked.elapsed() < long, "nobody came to the pipe");
            thread::sleep(Duration::from_millis(20));
        }
        let (kind, hello) = receive(&mut discord, long).unwrap();
        let hello: serde_json::Value = serde_json::from_slice(&hello).unwrap();
        assert_eq!((kind, hello["client_id"].as_str()), (HELLO, Some(GAME)));
        send(&mut discord, FRAME, &json!({ "cmd": "DISPATCH", "evt": "READY" })).unwrap();
        let (kind, said) = receive(&mut discord, long).unwrap();
        let said: serde_json::Value = serde_json::from_slice(&said).unwrap();
        assert_eq!((kind, said["cmd"].as_str()), (FRAME, Some("SET_ACTIVITY")));
        assert_eq!(said["args"]["pid"], 4321);
        assert_eq!(said["args"]["activity"]["details"], "Powered by SHEREXXX");
        send(&mut discord, PING, &json!({ "a": 1 })).unwrap();
        let (kind, body) = receive(&mut discord, long).unwrap();
        assert_eq!((kind, body.as_slice()), (PONG, br#"{"a":1}"#.as_slice()));
        drop(presence);
        let gone = Instant::now();
        while waiting(&discord).is_ok() {
            assert!(gone.elapsed() < long, "the status stayed after the game closed");
            thread::sleep(Duration::from_millis(50));
        }
    }
}
