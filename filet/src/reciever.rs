use crate::helpers::{FileInfo, Info, hashfile, progress_bar};

use std::io::Write;
use std::path::{Path, PathBuf};

use std::{
    cmp::min,
    fs,
    io::{self, Read},
    net::TcpStream,
};

pub struct FileReciver {
    pub socket: TcpStream,
    pub verbose: bool,
    pub savepath: PathBuf,
}

impl FileReciver {
    pub fn new(socket: TcpStream, verbose: bool, savepath: PathBuf) -> Self {
        Self {
            socket,
            verbose,
            savepath,
        }
    }
    pub fn recv(&mut self) -> io::Result<()> {
        let len_files = self.recvfs()?;
        let mut recved = 0usize;

        while recved < len_files.files {
            self.recvfile()?;
            recved += 1;
        }
        if self.verbose {
            println!("all files recieved");
        }
        Ok(())
    }

    fn recvfile(&mut self) -> io::Result<()> {
        let file_info = self.recvh()?;
        let filepath = Path::new(self.savepath.as_path()).join(&file_info.filename);
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(filepath)?;

        let file_size = file_info.filesize;
        let mut collected = 0;

        let bar = progress_bar(file_size as u64);

        // io::copy(&mut bar.wrap_read(&self.socket), &mut file)?;
        while collected < file_size {
            let mut buffer = vec![0u8; min(1024 * 72, file_size - collected)];
            let data = self.socket.read(&mut buffer)?;
            file.write_all(&mut buffer[..data])?;
            bar.inc(data as u64);
            collected += data;
        }

        if hashfile(PathBuf::from(file_info.filename)).unwrap() == file_info.checksum {
            println!("file recive correctly with the same hash");
            Ok(())
        } else {
            println!("file recieve but corrupted during tranaction");
            Ok(())
        }
    }

    fn recvh(&mut self) -> io::Result<FileInfo> {
        let mut buffer = [0_u8; 4];
        self.socket.read_exact(&mut buffer)?;
        let len = u32::from_be_bytes(buffer);

        let mut hlen = vec![0_u8; len as usize];
        self.socket.read_exact(&mut hlen)?;
        let fileinfo: FileInfo = serde_json::from_slice(&hlen).unwrap();
        Ok(fileinfo)
    }

    fn recvfs(&mut self) -> io::Result<Info> {
        let mut buf = [0u8; 4];
        self.socket.read_exact(&mut buf)?;
        let len = u32::from_be_bytes(buf);
        println!("len: {:?}", len);

        let mut hbuf = vec![0u8; len as usize];
        self.socket.read_exact(&mut hbuf)?;
        let files: Info = serde_json::from_slice(&hbuf).unwrap();
        println!("files: {:?}", files);
        Ok(files)
    }
}
