//! Stockage local sûr : dossier de données, lecture bornée, écriture atomique.
//!
//! Le logiciel tourne avec les droits administrateur. Les fichiers d'état sont
//! donc écrits sans suivre les liens symboliques ou les points d'analyse
//! (reparse points) et sans repli vers un dossier temporaire prévisible.

use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{FOLDERID_LocalAppData, SHGetKnownFolderPath};

/// Attribut Windows d'un lien symbolique, d'une jonction ou d'un point d'analyse.
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

/// Ouvre le chemin tel quel, sans suivre un lien symbolique ou un point d'analyse.
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;

static TEMP_COUNTER: AtomicU32 = AtomicU32::new(0);

/// Dossier `%LOCALAPPDATA%\FPSBooster`, obtenu par l'API Windows.
///
/// La variable d'environnement `LOCALAPPDATA` n'est pas utilisée et il n'existe
/// aucun repli vers `%TEMP%` : sans dossier valide, l'appelant reçoit une erreur.
pub fn app_data_dir() -> Option<PathBuf> {
    // SAFETY: appel sans pointeur; Windows alloue le chemin et le libère avec CoTaskMemFree.
    let raw =
        unsafe { SHGetKnownFolderPath(&FOLDERID_LocalAppData, Default::default(), None) }.ok()?;
    if raw.is_null() {
        return None;
    }
    // SAFETY: `raw` est une chaîne UTF-16 valide terminée par zéro, allouée par Windows.
    let path = unsafe { raw.to_string() };
    // SAFETY: `raw` provient de SHGetKnownFolderPath et n'est pas libéré ailleurs.
    unsafe { CoTaskMemFree(Some(raw.0.cast())) };
    let path = path.ok()?;
    if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path).join("FPSBooster"))
    }
}

fn is_reparse_or_symlink(metadata: &fs::Metadata) -> bool {
    metadata.file_type().is_symlink()
        || (metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0
}

/// Crée le dossier si besoin et refuse tout lien symbolique ou point d'analyse.
fn ensure_safe_dir(dir: &Path) -> io::Result<()> {
    match fs::symlink_metadata(dir) {
        Ok(metadata) => {
            if is_reparse_or_symlink(&metadata) {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "refusing a link or reparse point",
                ));
            }
            if !metadata.is_dir() {
                return Err(io::Error::new(
                    io::ErrorKind::AlreadyExists,
                    "path is not a directory",
                ));
            }
            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            fs::create_dir_all(dir)?;
            // Nouvelle vérification : le dossier vient peut-être d'être remplacé par un lien.
            let metadata = fs::symlink_metadata(dir)?;
            if is_reparse_or_symlink(&metadata) {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "refusing a link or reparse point",
                ));
            }
            Ok(())
        }
        Err(error) => Err(error),
    }
}

/// Écrit `content` dans `path` de façon atomique : fichier temporaire dans le
/// même dossier, synchronisation sur disque, puis renommage.
pub fn write_atomic(path: &Path, content: &str) -> io::Result<()> {
    let Some(dir) = path.parent() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "path has no parent folder",
        ));
    };
    ensure_safe_dir(dir)?;

    reject_link_or_dir(path, "refusing to replace a link or a directory")?;

    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("state");

    for _ in 0..8 {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temp = dir.join(format!(
            ".{file_name}.{}.{}.tmp",
            std::process::id(),
            counter
        ));

        let mut file = match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        };

        let written = file
            .write_all(content.as_bytes())
            .and_then(|_| file.sync_all());
        drop(file);

        if let Err(error) = written {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        // Vérification juste avant le renommage : le dossier et la cible ne doivent
        // pas avoir été remplacés par un lien ou un dossier entre-temps.
        if let Err(error) = ensure_safe_dir(dir)
            .and_then(|()| reject_link_or_dir(path, "refusing to replace a link or a directory"))
        {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        if let Err(error) = fs::rename(&temp, path) {
            let _ = fs::remove_file(&temp);
            return Err(error);
        }
        return Ok(());
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "cannot create a temporary file",
    ))
}

fn reject_link_or_dir(path: &Path, message: &'static str) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if is_reparse_or_symlink(&metadata) || metadata.is_dir() {
                return Err(io::Error::new(io::ErrorKind::PermissionDenied, message));
            }
            Ok(())
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Lit un petit fichier local en refusant les liens et les fichiers trop gros.
///
/// Le fichier est ouvert sans suivre les liens (`FILE_FLAG_OPEN_REPARSE_POINT`)
/// puis vérifié sur la poignée ouverte. Retourne `Ok(None)` si le fichier n'existe pas.
pub fn read_bounded(path: &Path, max_bytes: u64) -> io::Result<Option<Vec<u8>>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if is_reparse_or_symlink(&metadata) || metadata.is_dir() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "refusing a link or a directory",
                ));
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    }

    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
        .open(path)
    {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
    };

    // Vérification sur la poignée réellement ouverte : un lien glissé entre la
    // première vérification et l'ouverture est ainsi détecté.
    let metadata = file.metadata()?;
    if is_reparse_or_symlink(&metadata) || metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "refusing a link or a directory",
        ));
    }

    let mut data = Vec::new();
    let mut limited = (&file).take(max_bytes + 1);
    limited.read_to_end(&mut data)?;
    if data.len() as u64 > max_bytes {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "file is too large",
        ));
    }
    Ok(Some(data))
}

/// Supprime un fichier local en refusant liens, points d'analyse et dossiers.
///
/// Retourne `Ok(())` si le fichier n'existe pas.
pub fn remove_file_safe(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => {
            if is_reparse_or_symlink(&metadata) || metadata.is_dir() {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "refusing to remove a link or a directory",
                ));
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    }
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

/// Renomme un fichier local sans suivre de lien et sans écraser un lien ou un dossier.
pub fn rename_safe(from: &Path, to: &Path) -> io::Result<()> {
    let metadata = fs::symlink_metadata(from)?;
    if is_reparse_or_symlink(&metadata) || metadata.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "refusing to rename a link or a directory",
        ));
    }
    reject_link_or_dir(to, "refusing to replace a link or a directory")?;
    fs::rename(from, to)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fps-booster-test-{name}-{}-{}",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("create test dir");
        dir
    }

    #[test]
    fn writes_and_replaces_atomically() {
        let dir = temp_dir("atomic");
        let path = dir.join("state.txt");

        write_atomic(&path, "first").expect("first write");
        assert_eq!(fs::read_to_string(&path).unwrap(), "first");

        write_atomic(&path, "second").expect("second write");
        assert_eq!(fs::read_to_string(&path).unwrap(), "second");

        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_name() != "state.txt")
            .collect();
        assert!(leftovers.is_empty(), "temporary files must be removed");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn refuses_directories_and_links() {
        let dir = temp_dir("refuse");
        let sub = dir.join("subdir");
        fs::create_dir(&sub).unwrap();

        assert!(read_bounded(&sub, 16).is_err());
        assert!(write_atomic(&sub, "x").is_err());
        assert!(remove_file_safe(&sub).is_err());
        assert!(rename_safe(&sub, &dir.join("moved")).is_err());
        assert!(sub.is_dir(), "the directory must not be modified");

        let from = dir.join("from.txt");
        let target_dir = dir.join("target");
        fs::create_dir(&target_dir).unwrap();
        fs::write(&from, "data").unwrap();
        assert!(rename_safe(&from, &target_dir).is_err());
        assert!(from.exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_bounded_and_missing_files() {
        let dir = temp_dir("bounded");
        let path = dir.join("small.txt");
        fs::write(&path, "hello").unwrap();

        assert_eq!(read_bounded(&path, 16).unwrap(), Some(b"hello".to_vec()));
        assert!(read_bounded(&path, 4).is_err());
        assert!(read_bounded(&dir.join("missing.txt"), 16)
            .unwrap()
            .is_none());

        let _ = fs::remove_dir_all(&dir);
    }
}
