

pub mod terminal_clipboard{
use std::io;

#[cfg(not(target_os = "android"))]
use arboard::{Clipboard};

#[cfg(target_os = "android")]
use termux_clipboard;


    pub fn set_string(text:String) -> std::io::Result<()>{
        #[cfg(target_os = "android")]
        {
            Ok(termux_clipboard::set_string(&text.as_str()).unwrap())
    }

    #[cfg(not(target_os = "android"))]
    {
        let mut clip = Clipboard::new().unwrap();
        Ok(clip.set_text(text.as_str()).unwrap())
    }}

    pub fn get_string() -> io::Result<String>{
        #[cfg(target_os = "android")]
        {
            Ok(termux_clipboard::get_string().unwrap())
        }

        #[cfg(not(target_os = "android"))]
        {
            let mut content = Clipboard::new().unwrap();
           Ok(content.get_text().unwrap()) 
        }
    }
}