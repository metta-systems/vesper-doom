//! Export an IWAD's music as Standard MIDI Files.
//!
//! Reads every MUS lump (`D_*`) of the IWAD and converts it with Room's
//! `mus2midi` as the game does. With `--out-dir` it writes every song as
//! `<lump>.mid`, which Vesper's `sf2-trim` trims the SC-55 bank to (audio
//! decision D9.4): `just _wood-soundfont`. With `--song` and `--midi` it
//! writes one song.

use {
    anyhow::{Context, Result, bail, ensure},
    argh::FromArgs,
    std::{
        fs,
        path::{Path, PathBuf},
    },
    vesper_synth::Song,
};

/// Export an IWAD's music as Standard MIDI Files.
#[derive(FromArgs)]
struct Arguments {
    /// the IWAD whose MUS lumps are read
    #[argh(option)]
    wad: PathBuf,
    /// the directory to write every song to, as `<lump>.mid`
    #[argh(option)]
    out_dir: Option<PathBuf>,
    /// the one MUS lump to export (e.g. `D_E1M1`)
    #[argh(option)]
    song: Option<String>,
    /// where to write that song's MIDI file
    #[argh(option)]
    midi: Option<PathBuf>,
}

/// A MUS lump converted with Room's `mus2midi`, as the game converts it.
fn converted(name: &str, mus: &[u8]) -> Result<Vec<u8>> {
    let midi = room::engine::sound::mus2midi::mus2midi(mus)
        .with_context(|| format!("{name}: MUS conversion failed"))?;
    if let Err(error) = Song::parse(&midi) {
        bail!("{name}: {error:?}");
    }
    Ok(midi)
}

/// The MIDI file of the IWAD's song `name`.
fn song_midi(wad: &[u8], name: &str) -> Result<Vec<u8>> {
    let lumps = music_lumps(wad)?;
    let (lump, mus) = lumps
        .iter()
        .find(|(lump, _)| lump.eq_ignore_ascii_case(name))
        .with_context(|| format!("no MUS lump {name}"))?;
    converted(lump, mus)
}

/// Write `bytes` to `path`, making its directory.
fn write_output(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))
}

/// The MUS lumps of a WAD: name and bytes.
fn music_lumps(wad: &[u8]) -> Result<Vec<(String, &[u8])>> {
    ensure!(wad.len() >= 12, "WAD too short");
    ensure!(
        &wad[..4] == b"IWAD" || &wad[..4] == b"PWAD",
        "not a WAD file"
    );
    let dword = |offset: usize| -> Result<usize> {
        let bytes: [u8; 4] = wad
            .get(offset..offset + 4)
            .context("WAD directory truncated")?
            .try_into()?;
        Ok(usize::try_from(u32::from_le_bytes(bytes))?)
    };
    let count = dword(4)?;
    let directory = dword(8)?;
    let mut lumps = Vec::new();
    for entry in 0..count {
        let record = directory + entry * 16;
        let position = dword(record)?;
        let size = dword(record + 4)?;
        let name_bytes = wad.get(record + 8..record + 16).context("WAD truncated")?;
        let name: String = name_bytes
            .iter()
            .take_while(|&&byte| byte != 0)
            .map(|&byte| char::from(byte))
            .collect();
        let data = wad
            .get(position..position + size)
            .context("lump past the end")?;
        if name.starts_with("D_") && data.starts_with(b"MUS\x1a") {
            lumps.push((name, data));
        }
    }
    Ok(lumps)
}

fn main() -> Result<()> {
    let arguments: Arguments = argh::from_env();
    let wad =
        fs::read(&arguments.wad).with_context(|| format!("reading {}", arguments.wad.display()))?;
    match (arguments.out_dir, arguments.song, arguments.midi) {
        (None, Some(name), Some(midi_path)) => {
            let midi = song_midi(&wad, &name)?;
            write_output(&midi_path, &midi)?;
            println!(
                "{name}: {} bytes of MIDI: {}",
                midi.len(),
                midi_path.display()
            );
        }
        (Some(out_dir), None, None) => {
            let lumps = music_lumps(&wad)?;
            for (name, mus) in &lumps {
                write_output(&out_dir.join(format!("{name}.mid")), &converted(name, mus)?)?;
            }
            println!("{} songs: {}", lumps.len(), out_dir.display());
        }
        _ => bail!("give either --out-dir, or --song and --midi"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use {
        super::{music_lumps, song_midi},
        std::{fs, path::Path},
        vesper_synth::Song,
    };

    fn wad() -> Vec<u8> {
        fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../wad/doom1.wad")).unwrap()
    }

    /// The exported song is the MUS lump through Room's `mus2midi`, byte for
    /// byte, as Room's music tests make it.
    #[test]
    fn exports_e1m1_as_the_game_converts_it() {
        let wad = wad();
        let midi = song_midi(&wad, "D_E1M1").unwrap();
        let lumps = music_lumps(&wad).unwrap();
        let (_, mus) = lumps.iter().find(|(name, _)| name == "D_E1M1").unwrap();
        assert_eq!(midi, room::engine::sound::mus2midi::mus2midi(mus).unwrap());
        assert!(midi.starts_with(b"MThd"));
        let song = Song::parse(&midi).unwrap();
        assert_eq!(song.division, 70, "one tick per MUS tick at 120 bpm");
        assert!(!song.events.is_empty());
        // Names match without regard to case, as WAD lump names do.
        assert_eq!(song_midi(&wad, "d_e1m1").unwrap(), midi);
    }

    #[test]
    fn refuses_a_missing_song() {
        let error = song_midi(&wad(), "D_NOSUCH").unwrap_err();
        assert_eq!(error.to_string(), "no MUS lump D_NOSUCH");
    }

    /// The shareware IWAD's 13 songs, as `--out-dir` writes them.
    #[test]
    fn finds_the_shareware_songs() {
        assert_eq!(music_lumps(&wad()).unwrap().len(), 13);
    }
}
