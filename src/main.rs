use clipsync::{ClipboardReciver, ClipboardSender};
use filet::{FileReciver, FileSender};
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "fct")]
#[command(author = "Abdul, <Abdurrahmanumar360@gmail.com>")]
#[command(version = "1.0")]
#[command(about = "file transfer program written in rust",long_about=None)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[arg(short, long, default_value_t = false)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Command {
    ///server mode starts a server
    Server {
        ///address to bind
        #[command(flatten)]
        adress: Address,

        #[command(subcommand)]
        /// work kind send or recv
        kind: Kind,
    },
    ///client mode connect to a server
    Client {
        #[command(flatten)]
        address: Address,
        #[command(subcommand)]
        kind: Kind,
    },
}

#[derive(Args, Debug)]
struct Address {
    ///ip address to bind/connect defaut localhost
    #[arg(long, default_value = "127.0.0.1")]
    ip: Ipv4Addr,
    //port number to bind/connect default 9090
    #[arg(short, long, default_value_t = 9090)]
    port: u16,
}

#[derive(Subcommand)]
enum Kind {
    ///sending mode
    Send {
        #[command(subcommand)]
        type_: SendType,
    },
    ///recieving mode
    Recv {
        #[command(subcommand)]
        type_: RecvType,
    },
}

#[derive(Subcommand)]
///transfer type file or clipboard
enum SendType {
    ///file transfer with specified filename
    File {
        #[arg(required=true,num_args=1..)]
        file: Vec<PathBuf>,
    },
    //clipboard transfer for streaming you will specify --stream
    Clipboard {
        #[arg(long, default_value_t = false)]
        stream: bool,
    },
}

#[derive(Subcommand)]
///send type
enum RecvType {
    ///file transfer with specified filename
    File {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
    ///clipboard transfer for streaming you will specify --stream
    Clipboard {
        #[arg(long, default_value_t = false)]
        stream: bool,
    },
}

fn main () {
    let prog = Cli::parse();
    let verbose = prog.verbose;

    match prog.command {
        Command::Server { adress, kind } => {
            let server = server(&adress).unwrap();
            println!("[SERVER] listening [{adress:?}].....");
            match kind {
                Kind::Send { type_ } => {
                    println!("[SENDNG MODE]");
                    match type_ {
                        SendType::File { file } => {
                            println!("[FILE SENDING MODE]");
                            let mut sender = FileSender::new(server, verbose);
                            sender.send(&file).unwrap();
                        }
                        SendType::Clipboard { stream } => {
                            println!("[CLIPBORD SENDING MODE]");
                            let mut clipsender = ClipboardSender::new(server, verbose, stream);
                            clipsender.send().unwrap();
                        }
                    }
                }

                Kind::Recv { type_ } => {
                    println!("[RECVING MODE]");
                    match type_ {
                        RecvType::File { path } => {
                            println!("[FILE RECVING MODE]");
                            let mut recver = FileReciver::new(server, verbose, path);
                            recver.recv().unwrap();
                        }
                        RecvType::Clipboard { stream } => {
                            println!("[CLIPBOARD RECVING MODE]");
                            let mut clipborad = ClipboardReciver::new(server, verbose, stream);
                            clipborad.recv().unwrap();
                        }
                    }
                }
            }
        }

        Command::Client { address, kind } => {
            let client = client(&address).unwrap();
            match kind {
                Kind::Send { type_ } => match type_ {
                    SendType::File { file } => {
                        let mut sender = FileSender::new(client, verbose);
                        sender.send(&file).unwrap();
                    }
                    SendType::Clipboard { stream } => {
                        let mut clipsender = ClipboardSender::new(client, verbose, stream);
                        clipsender.send().unwrap();
                    }
                },
                Kind::Recv { type_ } => match type_ {
                    RecvType::File { path } => {
                        let mut recver = FileReciver::new(client, verbose, path);
                        recver.recv().unwrap();
                    }
                    RecvType::Clipboard { stream } => {
                        let mut clipborad = ClipboardReciver::new(client, verbose, stream);
                        clipborad.recv().unwrap();
                    }
                },
            }
        }
    }
}

fn server(address: &Address) -> io::Result<TcpStream> {
    let addr = SocketAddr::new(IpAddr::V4(address.ip), address.port);
    let socket = TcpListener::bind(addr).expect("error while instanciating server");
    println!("server is listening on {:?}:{:?}", addr.ip(), addr.port());
    let (conn, adr) = socket
        .accept()
        .expect("error while accepting client connection");
    println!("NEW: connection from : {}", adr);
    Ok(conn)
}

fn client(address: &Address) -> io::Result<TcpStream> {
    let addr = SocketAddr::new(IpAddr::V4(address.ip), address.port);
    let conn = TcpStream::connect(addr).expect("error while connecting to server");
    println!("CONNECTED to server with : {}", addr);

    Ok(conn)
}
