use std::io::Read;
use std::net::TcpStream;

use crate::history::{History, Kind};
use crate::clipboard::terminal_clipboard;

pub struct ClipboardReciver {
    pub socket: TcpStream,
    pub verbose: bool,
    pub stream: bool,
}

impl ClipboardReciver {
    pub fn new(socket: TcpStream, verbose: bool, stream: bool) -> Self {
        Self {
            socket,
            verbose,
            stream,
        }
    }

    fn recvtext(&mut self) -> String {
        let mut buffer = [0u8; 4];
        self.socket.read_exact(&mut buffer).unwrap_or(());
        let length = u32::from_be_bytes(buffer);
        if length < 1 {
            return "".to_string();
        }
        println!("length recved : {length}");

        let mut text_buf = vec![0u8; length as usize];
        self.socket.read_exact(&mut text_buf).unwrap();
        println!("clipboard recved");

        String::from_utf8_lossy(&text_buf).to_string()
    }

    pub fn recv(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let kind = Kind::Recv;
        let history = History::new(self.verbose, kind);
        match self.stream {
            true => {
                let mut last_recv = "".to_string();

                loop {
                    let text = self.recvtext();
                    if text == "".to_string() {
                        continue;
                    }
                    if text != last_recv {
                        terminal_clipboard::set_string(text.clone()).unwrap();
                        history.save(text.as_str().to_string()).unwrap();
                        last_recv = text;
                        if self.verbose {
                            println!("[NEW] clipboard recieved!!!")
                        }
                    }
                }
            }
            false => {
                let text = self.recvtext();
                terminal_clipboard::set_string(text).unwrap();
                Ok(())
            }
        }
    }
}
