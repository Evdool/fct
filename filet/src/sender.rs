use std::cmp;
use std::io::Read;
use std::path::PathBuf;
use std::{
    fs,
    io::{self, Write},
    net::TcpStream,
    path::Path,
};

use crate::helpers::{FileInfo, Info, progress_bar};

const CHUNK_SIZE: usize = 72 * 1024;

pub struct FileSender {
    pub socket: TcpStream,
    pub verbose: bool,
}

impl FileSender {
    pub fn new(socket: TcpStream, verbose: bool) -> Self {
        //new method
        // to use :
        // example:
        // ```let new_instance = FileSender::new(socket,verbose)```;
        Self { socket, verbose }
    }
    fn sendfile(&mut self, file: &Path) -> io::Result<()> {
        let info = FileInfo::new(file)?;
        //.expect("error while getting file info");

        let header = info.tovec()?;
        let len = header.len() as u32;
        //.expect("error while converting file info to json");

        let mut filep = fs::File::open(file)?;
        //.expect("error while opening file");
        self.socket.write_all(&len.to_be_bytes())?;
        self.socket.write_all(&header)?;
        self.socket.flush()?;
        //.expect("error while sending header to client");
        if self.verbose {
            println!("sending file: {:?}", file);
        }

        let file_size = info.filesize;
        let bar = progress_bar(file_size as u64);
        let mut sent = 0;


        
        while sent < file_size {
            
            let mut buffer_size = vec![0u8; cmp::min(CHUNK_SIZE, file_size - sent)];
            let data = filep.read(&mut buffer_size)?;
            let buffer = &buffer_size[..data];
            self.socket.write_all(buffer)?;
            bar.inc(data as u64);
            sent += data;
        }
        bar.finish_with_message("file sent");
        Ok(())
    }

    pub fn send(&mut self, files: &[PathBuf]) -> io::Result<()> {
        let info = Info { files: files.len() };

        let header = serde_json::to_vec(&info)?;
        let len = header.len() as u32;

        self.socket.write_all(&len.to_be_bytes())?;
        self.socket.write_all(&header)?;
        self.socket.flush()?;

        let mut sent = 0usize;
        while sent < files.len() {
            let file = files[sent].clone();
            self.sendfile(file.as_path())?;
            sent += 1;
        }
        Ok(())
    }
}
