use serde::{Deserialize, Serialize};
use std::io::Write;
use std::{env, fs};

use chrono::Local;

// const HOME_DIR:PathBuf = env::home_dir().expect("failed to get home path").join(".clipsync_rusts");
const HISTORY_FILE: &str = ".clipsync_rust";

#[derive(Serialize, Deserialize)]
struct Field {
    date: String,
    time: String,
    kind: Kind,
    data: String,
}

pub struct History {
    pub verbose: bool,
    pub kind: Kind,
}
#[derive(Serialize, Deserialize, Clone)]
pub enum Kind {
    Send,
    Recv,
}

impl History {
    pub fn new(verbose: bool, kind: Kind) -> Self {
        Self { verbose, kind }
    }
    fn writetofile(&self, data: String) {
        let history_file = env::home_dir()
            .expect("failed to get home path")
            .join(HISTORY_FILE);
        println!("history file: {history_file:?}");
        let mut file = fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(history_file)
            .unwrap();

        let datetime = Local::now();
        let date = datetime.date_naive().to_string();
        let time = datetime.time().to_string();

        let payload = Field {
            date: date,
            time: time,
            kind: self.kind.clone(),
            data: data,
        };

        let sr = serde_json::to_vec(&payload).unwrap();

        file.write(&sr).unwrap();
        file.write(b"\n").unwrap();
        if self.verbose {
            println!("history updated");
        }
    }

    pub fn save(&self, data: String) -> Result<(), Box<dyn std::error::Error>> {
        self.writetofile(data);
        Ok(())
    }
}

#[cfg(test)]
mod test {

    #[test]
    fn test_time() {
        println!("text: {}", terminal_clipboard::get_string().unwrap());
    }
}
