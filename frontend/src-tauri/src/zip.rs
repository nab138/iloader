// implementation borrowed from https://github.com/zip-rs/zip2/blob/master/examples/write_dir.rs

use std::{fs::File, path::Path};

use rootcause::{option_ext::OptionExt, prelude::*};
use walkdir::WalkDir;
use zip::{result::ZipError, write::SimpleFileOptions};

pub fn zip_dir(src_dir: &Path) -> Result<Vec<u8>, Report> {
    if !Path::new(src_dir).is_dir() {
        return Err(ZipError::FileNotFound.into());
    }

    let file = Vec::new();

    let walkdir = WalkDir::new(src_dir);

    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(file));
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .unix_permissions(0o755);

    // SECURITY NOTE: Any error after this point may leave a partial or corrupt
    // zip file.
    // This can lead to data integrity issues or race conditions (e.g., TOCTOU)
    // if other processes access the incomplete file. A robust application
    // should mitigate this, for example by writing to a temporary file and
    // renaming it on success to ensure atomicity.
    for entry_result in walkdir.into_iter() {
        let entry = entry_result?;
        let path = entry.path();
        let path_stripped = path.strip_prefix(src_dir)?;
        let path_as_string = path_stripped.to_str().map(str::to_owned).ok_or_report()?;

        // Write file or directory explicitly
        // Some unzip tools unzip files with directory paths correctly, some do not!
        if path.is_file() {
            println!(
                "adding file {:?} as {:?} ...",
                path.display(),
                path_stripped.display()
            );
            zip.start_file(path_as_string, options)?;
            let mut f = File::open(path)?;

            std::io::copy(&mut f, &mut zip)?;
        } else if !path_stripped.as_os_str().is_empty() {
            // Only if not root! Avoids path spec / warning
            // and mapname conversion failed error on unzip
            println!(
                "adding dir '{}' as '{}' ...",
                path.display(),
                path_stripped.display()
            );
            zip.add_directory(path_as_string, options)?;
        }
    }
    let cursor = zip.finish()?;
    Ok(cursor.into_inner())
}
