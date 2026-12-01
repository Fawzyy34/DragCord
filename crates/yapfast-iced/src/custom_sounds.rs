//! The user's own sound files for Yapfast's sounds and call tones, kept on
//! this device decoded, as 48 kHz interleaved stereo PCM.

use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{self, BufWriter, Read, Write},
    path::{Path, PathBuf},
    sync::Arc,
};

use yapfast_core::{
    ring::Tone,
    sounds::{RATE, Sound},
    themes::media::{self, SoundSlot},
};

pub(crate) type CustomSounds = BTreeMap<SoundSlot, Arc<[i16]>>;

/// What a sound plays while the custom set is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Choice {
    /// What it plays without the custom set: the theme's sound, the set's
    /// sound or the call tone.
    #[default]
    Default,
    /// The file uploaded for it.
    File,
}

pub(crate) fn ring_slot(tone: Tone) -> SoundSlot {
    match tone {
        Tone::Incoming => SoundSlot::Ring,
        Tone::Outgoing => SoundSlot::Ringback,
    }
}

fn path(root: &Path, slot: SoundSlot) -> PathBuf {
    root.join("custom-sounds")
        .join(format!("{}.pcm", slot.name()))
}

pub(crate) fn decode(slot: SoundSlot, file: &Path) -> Result<Arc<[i16]>, String> {
    let bytes = read(file, media::MAX_SOUND_BYTES)
        .map_err(|error| format!("Couldn't read the selected file. {error}"))?;
    let samples =
        media::decode_sound(file, &bytes).map_err(|error| format!("The selected file {error}."))?;
    let longest = slot.longest();
    if media::seconds(&samples) > longest {
        return Err(format!("Use a sound no longer than {longest} seconds."));
    }
    Ok(samples.into())
}

// Original Discord CDN assets. A mention deliberately reuses Message's samples.
const CLASSIC: [(SoundSlot, &str); 13] = [
    (SoundSlot::Join, "b135ff6c8e091b43"),
    (SoundSlot::Leave, "7b9a183742515fc2"),
    (SoundSlot::Mute, "2d3b4ba32c34c862"),
    (SoundSlot::Unmute, "e74c4a06134a20e4"),
    (SoundSlot::Deafen, "529ff198eac567af"),
    (SoundSlot::Undeafen, "b150f03c89944403"),
    (SoundSlot::Message, "3ed22d14f3c30bc4"),
    (SoundSlot::ViewerJoin, "3d2af2764581bb2e"),
    (SoundSlot::ViewerLeave, "24ae9dc0184bd570"),
    (SoundSlot::StreamStart, "abe52a3c92953edb"),
    (SoundSlot::StreamStop, "cbff07b5a83e0321"),
    (SoundSlot::Ring, "c2a7111bb44b8da0"),
    (SoundSlot::Ringback, "5146737af413d88e"),
];

fn classic_root(root: &Path) -> PathBuf {
    root.join("discord-classic")
}

pub(crate) fn load_classic(root: &Path) -> Option<CustomSounds> {
    let mut sounds = load(&classic_root(root));
    if !CLASSIC.iter().all(|(slot, _)| sounds.contains_key(slot)) {
        return None;
    }
    sounds.insert(SoundSlot::Mention, sounds[&SoundSlot::Message].clone());
    Some(sounds)
}

pub(crate) async fn import_classic(root: PathBuf) -> Result<CustomSounds, String> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("Discord(Y)/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(12))
        .build()
        .map_err(|error| error.to_string())?;
    let mut sounds = CustomSounds::new();
    for (slot, asset) in CLASSIC {
        let mut response = client
            .get(format!("https://discord.com/assets/{asset}.mp3"))
            .send()
            .await
            .map_err(|error| error.without_url().to_string())?;
        if !response.status().is_success() {
            return Err(format!(
                "Discord returned {} for {}.",
                response.status(),
                slot.name()
            ));
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|error| error.without_url().to_string())?
        {
            if (bytes.len() + chunk.len()) as u64 > media::MAX_SOUND_BYTES {
                return Err(format!("The {} sound exceeded 1 MiB.", slot.name()));
            }
            bytes.extend_from_slice(&chunk);
        }
        let decoded = tokio::task::spawn_blocking(move || {
            media::decode_sound(Path::new("discord.mp3"), &bytes)
        })
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| format!("The {} sound {error}.", slot.name()))?;
        if media::seconds(&decoded) > slot.longest() {
            return Err(format!("The {} sound was too long.", slot.name()));
        }
        sounds.insert(slot, decoded.into());
    }
    tokio::task::spawn_blocking(move || {
        for (&slot, samples) in &sounds {
            save(&classic_root(&root), slot, samples)
                .map_err(|error| format!("Couldn't cache {}. {error}", slot.name()))?;
        }
        sounds.insert(SoundSlot::Mention, sounds[&SoundSlot::Message].clone());
        Ok(sounds)
    })
    .await
    .map_err(|error| error.to_string())?
}

pub(crate) fn load(root: &Path) -> CustomSounds {
    let mut sounds = CustomSounds::new();
    let slots = Sound::ALL
        .map(SoundSlot::of_sound)
        .into_iter()
        .chain(Tone::ALL.map(ring_slot));
    for slot in slots {
        let max_bytes = (slot.longest() * RATE as f32) as u64 * 4;
        match read(&path(root, slot), max_bytes) {
            Ok(bytes) if !bytes.is_empty() && bytes.len().is_multiple_of(4) => {
                let (pairs, _) = bytes.as_chunks::<2>();
                let samples = pairs.iter().copied().map(i16::from_le_bytes).collect();
                sounds.insert(slot, samples);
            }
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                tracing::warn!(?slot, %error, "could not load a custom sound");
            }
            Ok(_) | Err(_) => {}
        }
    }
    sounds
}

pub(crate) fn save(root: &Path, slot: SoundSlot, samples: &[i16]) -> io::Result<()> {
    let path = path(root, slot);
    let folder = path.parent().expect("a custom sound has a folder");
    fs::create_dir_all(folder)?;
    let mut file = tempfile::NamedTempFile::new_in(folder)?;
    {
        let mut writer = BufWriter::new(file.as_file_mut());
        for sample in samples {
            writer.write_all(&sample.to_le_bytes())?;
        }
        writer.flush()?;
    }
    file.persist(path).map_err(|error| error.error)?;
    Ok(())
}

pub(crate) fn remove(root: &Path, slot: SoundSlot) -> io::Result<()> {
    match fs::remove_file(path(root, slot)) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

fn read(path: &Path, max: u64) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.take(max + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "The file is too large.",
        ));
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "downloads audio from Discord's public CDN"]
    fn discord_classic_imports_all_slots_and_shares_message_audio() {
        let _ = yapfast_core::init_tls();
        let root = tempfile::tempdir().unwrap();
        assert!(load_classic(root.path()).is_none());
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let sounds = runtime
            .block_on(import_classic(root.path().to_path_buf()))
            .unwrap();
        let cached = load_classic(root.path()).unwrap();
        assert_eq!(sounds.len(), 14);
        assert_eq!(cached, sounds);
        assert!(Arc::ptr_eq(
            &cached[&SoundSlot::Message],
            &cached[&SoundSlot::Mention]
        ));
        assert!(!root.path().join("custom-sounds").exists());
    }

    #[test]
    fn custom_sounds_survive_reopen_and_can_be_replaced_or_removed() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../testing/fixtures/soundboard-tone.mp3");
        let imported = decode(SoundSlot::Ring, &fixture).unwrap();
        save(root, SoundSlot::Message, &[100, -100]).unwrap();
        save(root, SoundSlot::Ring, &imported).unwrap();
        save(root, SoundSlot::Ringback, &[200, -200]).unwrap();
        save(root, SoundSlot::Message, &[300, -300]).unwrap();
        let sounds = load(root);
        assert_eq!(sounds[&SoundSlot::Message].as_ref(), &[300, -300]);
        assert_eq!(sounds[&SoundSlot::Ring], imported);
        assert_eq!(sounds[&SoundSlot::Ringback].as_ref(), &[200, -200]);

        remove(root, SoundSlot::Ring).unwrap();
        remove(root, SoundSlot::Ring).unwrap();
        assert!(!load(root).contains_key(&SoundSlot::Ring));
        assert!(load(root).contains_key(&SoundSlot::Ringback));
    }
}
