use core::str;
use std::io::Read;
use std::path::{Path, PathBuf};

use hex::encode;
use indicatif::{ProgressBar, ProgressStyle};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{cmp::min, fs, io};

#[derive(Serialize, Deserialize, Debug)]
pub struct Info {
    pub files: usize,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct Accept {
    pub checksum: Option<String>,
    pub exists: bool,
    pub seek: usize,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct FileInfo {
    pub filename: String,
    pub filesize: usize,
    pub checksum: String,
    pub filepath: PathBuf,
}

impl FileInfo {
    pub fn new(file: &Path) -> io::Result<Self> {
        let filename = file
            .file_name()
            .unwrap_or_else(|| std::ffi::OsStr::new("unknown"))
            .to_str()
            .unwrap_or("unknown")
            .to_string();

        let filesize = file.metadata().map(|m| m.len() as usize).unwrap_or(0);

        let checksum = hashfile(file.to_path_buf()).unwrap();
        let filepath = file.to_path_buf();

        Ok(Self {
            filename,
            filesize,
            checksum,
            filepath,
        })
    }

    pub fn tovec(&self) -> io::Result<Vec<u8>> {
        Ok(serde_json::to_vec(&self)?)
    }
}

pub fn hashfile(file: PathBuf) -> io::Result<String> {
    if !file.is_file() {
        Err(io::Error::new(
            io::ErrorKind::NotADirectory,
            "only file is accepted",
        ))?
    }
    let filesize = file.metadata().map(|i| i.len() as usize)?;
    let mut readed = 0;
    let mut filep = fs::File::open(file).unwrap();
    let mut hasher = Sha256::new();

    while filesize < readed {
        let mut reader = vec![0u8; min(72 * 1024, filesize - readed)];
        let data = filep.read(&mut reader)?;
        let buffer = &reader[..data];
        hasher.update(buffer);
        readed += data;
    }
    let bin = hasher.finalize();
    let hash = encode(bin);
    Ok(hash)
}

pub fn progress_bar(totalsize: u64) -> ProgressBar {
    let bar = ProgressBar::new(totalsize);
    bar.set_style(ProgressStyle::with_template("{spinner:.green} [{elapsed_precise:.red}] [{wide_bar:.cyan/blue}] {bytes}/{bytes_total} ({eta}) ")
        .unwrap().progress_chars("## "));
    bar
}
