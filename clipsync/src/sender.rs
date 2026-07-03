use std::io;
// use std::io;
use std::{io::Write, net::TcpStream};

use crate::history::{History, Kind};
use crate::clipboard::terminal_clipboard;



pub struct ClipboardSender {
    pub socket: TcpStream,
    pub verbose: bool,
    pub stream: bool,
}

// enum TextKind {
//     Pipe,
//     Clipboard
    
// }
impl ClipboardSender {
    pub fn new(socket: TcpStream, verbose: bool, stream: bool) -> Self {
        Self {
            socket,
            verbose,
            stream,
        }
    }
    fn sendtext(&mut self, text: &String) {
        let length = text.len() as u32;

        self.socket.write_all(&length.to_be_bytes()).unwrap();
        println!("length sent: {length}");
        self.socket.write_all(&text.as_bytes()).unwrap();
        println!("clipboard sent");
    }

    pub fn send(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let pipedtext:Option<String> = Some(io::read_to_string(io::stdin())?);
        
        let kind = Kind::Send;
        let history = History::new(self.verbose, kind);

        match self.stream {
            true => {
                let mut lastsend = String::new();

                loop {

                    let content = terminal_clipboard::get_string().unwrap();

                    if lastsend != content {
                        self.sendtext(&content);
                        history.save(content.clone()).unwrap();
                        lastsend = content;
                        if self.verbose {
                            println!("[NEW] clipboard sent");
                        }
                    }
                }
            }
            false => {

                let text = match  pipedtext{
                    Some(text_) => text_,
                    None => terminal_clipboard::get_string()?
                    
                };
             
                self.sendtext(&text);
                history.save(text)?;
                Ok(())
            }
        }
    }
}
