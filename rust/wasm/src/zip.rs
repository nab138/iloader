use std::{
    io::{Cursor, Read, Write},
    path::PathBuf,
};

use iloader_core::error::AppError;

pub fn extract_ipa_to_vfs(buffer: &[u8], dest_dir: &str) -> Result<PathBuf, AppError> {
    let cursor = Cursor::new(buffer);
    let mut archive = zip::ZipArchive::new(cursor)
        .map_err(|e| AppError::Misc(format!("Failed to open zip: {e:?}")))?;

    let dest_path = PathBuf::from(dest_dir);
    let mut app_path = None;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| AppError::Misc(format!("Failed to read zip file at index {i}: {e:?}")))?;

        let relative_path = file.enclosed_name().unwrap_or(PathBuf::from("unknown"));
        let outpath = dest_path.join(relative_path.clone());

        if let Some(ext) = relative_path.extension() {
            if ext == "app" && app_path.is_none() {
                app_path = Some(outpath.clone());
            }
        }

        if file.name().ends_with('/') {
            let _ = isideload_vfs::fs::create_dir_all(&outpath);
        } else {
            if let Some(p) = outpath.parent() {
                let _ = isideload_vfs::fs::create_dir_all(p);
            }

            let is_symlink = file
                .unix_mode()
                .is_some_and(|mode| mode & 0o170000 == 0o120000);

            if is_symlink {
                let mut target_path = String::new();
                file.read_to_string(&mut target_path)
                    .map_err(|e| AppError::Misc(format!("Failed to read symlink target: {e:?}")))?;

                isideload_vfs::fs::symlink(&target_path, &outpath)
                    .map_err(|e| AppError::Misc(format!("Failed to create symlink: {e:?}")))?;
            } else {
                let mut outfile_buf = Vec::new();
                file.read_to_end(&mut outfile_buf)
                    .map_err(|e| AppError::Misc(format!("Failed to read file from zip: {e:?}")))?;

                isideload_vfs::fs::write(&outpath, outfile_buf)
                    .map_err(|e| AppError::Misc(format!("Failed to write file to VFS: {e:?}")))?;

                if let Some(mode) = file.unix_mode() {
                    if let Ok(mut perms) =
                        isideload_vfs::fs::metadata(&outpath).map(|m| m.permissions())
                    {
                        use isideload_vfs::fs::PermissionsExt;
                        perms.set_mode(mode);
                        let _ = isideload_vfs::fs::set_permissions(&outpath, perms);
                    }
                }
            }
        }
    }

    app_path.ok_or_else(|| AppError::Misc("Could not find a .app directory inside the IPA".into()))
}

pub fn export_ipa(app_path: &PathBuf) -> Result<Vec<u8>, AppError> {
    let app_name = app_path
        .file_name()
        .ok_or_else(|| AppError::Misc("Invalid app path".into()))?;

    let buffer = Cursor::new(Vec::new());
    let mut zip: zip::ZipWriter<Cursor<Vec<u8>>> = zip::ZipWriter::new(buffer);

    fn add_path_with_prefix<W: std::io::Write + std::io::Seek>(
        zip: &mut zip::ZipWriter<W>,
        root: &PathBuf,
        path: &PathBuf,
        prefix: &str,
    ) -> Result<(), AppError> {
        let md = isideload_vfs::fs::metadata(path)
            .map_err(|e| AppError::Misc(format!("Failed to stat path {:?}: {e:?}", path)))?;

        if md.is_dir() {
            let read_dir = isideload_vfs::fs::read_dir(path)
                .map_err(|e| AppError::Misc(format!("Failed to read dir {:?}: {e:?}", path)))?;

            for entry in read_dir {
                let entry =
                    entry.map_err(|e| AppError::Misc(format!("Read dir entry error: {e:?}")))?;
                let entry_path = entry.path();
                add_path_with_prefix(zip, root, &entry_path, prefix)?;
            }
        } else {
            let rel = path
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().replace('\\', "/"))
                .unwrap_or_else(|_| path.to_string_lossy().replace('\\', "/"));

            let archive_name = if rel.is_empty() {
                prefix.to_string()
            } else {
                format!(
                    "{}/{}",
                    prefix.trim_end_matches('/'),
                    rel.trim_start_matches('/')
                )
            };

            let is_symlink = isideload_vfs::fs::symlink_metadata(path)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false);

            if is_symlink {
                let target = isideload_vfs::fs::read_link(path).map_err(|e| {
                    AppError::Misc(format!("Failed to read symlink {:?}: {e:?}", path))
                })?;
                let target_str = target.to_string_lossy().into_owned();
                let options = zip::write::SimpleFileOptions::default();
                zip.start_file(archive_name, options)
                    .map_err(|e| AppError::Misc(format!("Failed to start zip entry: {e:?}")))?;
                zip.write_all(target_str.as_bytes()).map_err(|e| {
                    AppError::Misc(format!("Failed to write symlink into zip: {e:?}"))
                })?;
            } else {
                let data = isideload_vfs::fs::read(path).map_err(|e| {
                    AppError::Misc(format!("Failed to read file {:?}: {e:?}", path))
                })?;
                let options = zip::write::SimpleFileOptions::default();
                zip.start_file(archive_name, options)
                    .map_err(|e| AppError::Misc(format!("Failed to start zip entry: {e:?}")))?;
                zip.write_all(&data)
                    .map_err(|e| AppError::Misc(format!("Failed to write file into zip: {e:?}")))?;
            }
        }

        Ok(())
    }

    let prefix = format!("Payload/{}", app_name.to_string_lossy());
    add_path_with_prefix(&mut zip, app_path, app_path, &prefix)?;

    let writer = zip
        .finish()
        .map_err(|e| AppError::Misc(format!("Failed to finish zip: {e:?}")))?;

    let bytes = writer.into_inner();

    Ok(bytes)
}
