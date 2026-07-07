use crate::helpers::{hashfile, progress_bar, Accept, FileInfo, Info};

use std::fs::{File, OpenOptions};
use std::io::{Error, ErrorKind, Write};
use std::path::{Path, PathBuf};

use std::vec;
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
        let filep = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&filepath);

        let mut file:Result<File,std::io::Error> = match filep {
            Ok( file_) => {
                let checksum = None;
                let seek = 0;
                let exists = false;

                let accept = Accept {
                    checksum,
                    exists,
                    seek,
                };
                let header = serde_json::to_vec(&accept)?;
                let len = header.len() as u32;
                self.socket.write_all(&len.to_be_bytes())?;
                self.socket.write_all(&header)?;
                Ok(file_)
            }

            Err(err) => {
                println!("file exists");
                if err.kind() == ErrorKind::AlreadyExists {
                    let file = OpenOptions::new().append(true).open(&filepath)?;

                    let checksum = hashfile(filepath)?;
                    let seek = file.metadata().iter().len();


                    let accept = Accept {
                        checksum:Some(checksum.clone()),
                        exists: true,
                        seek: seek
                    };
                    let header = serde_json::to_vec(&accept)?;
                    let len = header.len() as u32;
                    self.socket.write_all(&len.to_be_bytes())?;
                    self.socket.write_all(&header)?;

                    
                    if checksum == file_info.checksum.clone() {
                        println!("file alredy there verified by hash");
                        return Err(Error::new(ErrorKind::AlreadyExists,"even though file alredy exist"));
                    }
                    Ok(file)
                } else {
                    todo!()
                }
            }
        };

        let file_size = file_info.filesize;
        let mut collected = 0;

        let bar = progress_bar(file_size as u64);

        while collected < file_size {
            let mut buffer = vec![0u8; min(1024 * 72, file_size - collected)];
            let data = self.socket.read(&mut buffer)?;


            file.unwrap().write_all(&buffer[..data])?;
            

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

        let mut hbuf = vec![0u8; len as usize];
        self.socket.read_exact(&mut hbuf)?;
        let files: Info = serde_json::from_slice(&hbuf).unwrap();
        println!("{:?} files to be recieved.", files);
        Ok(files)
    }
}
