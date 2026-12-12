use crate::store::Store;

use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    result::Result,
    sync::{Arc, Mutex},
    thread,
};

pub struct Server {
    store: Arc<Mutex<Store>>,
}

impl Server {
    pub fn new(store: Store) -> Server {
        Server {
            store: Arc::new(Mutex::new(store)),
        }
    }

    pub fn listen(&self, port: u16) {
        println!("[RUNNING] Server started listening port {}...", port);

        let listener = TcpListener::bind(format!("127.0.0.1:{port}")).unwrap();

        for stream in listener.incoming() {
            let store = Arc::clone(&self.store);
            thread::spawn(move || {
                handle_request(store, stream.unwrap());
            });
        }
    }
}

fn handle_request(store: Arc<Mutex<Store>>, mut tcp_stream: TcpStream) {
    let mut reader = BufReader::new(tcp_stream.try_clone().unwrap());

    let mut line = String::new();
    loop {
        line.clear();

        if reader.read_line(&mut line).unwrap() == 0 {
            break;
        }

        let command = line.trim();
        eprint!("[DEBUG] Command received: {command}, ");
        let result = handle_command(&store, command);
        let _ = match result {
            Ok(content) => {
                eprintln!("result: {content}");
                writeln!(tcp_stream, "{content}")
            }
            Err(error) => {
                eprintln!("error");
                eprintln!("[ERROR] {error}");
                writeln!(tcp_stream, "{error}")
            }
        };
    }
}

fn handle_command(store: &Arc<Mutex<Store>>, command: &str) -> Result<String, String> {
    let command_parts: Vec<&str> = command.split_whitespace().collect();
    let mut store = store.lock().unwrap();
    match command_parts.as_slice() {
        ["ping", message @ ..] => Ok(if message.is_empty() {
            "pong".into()
        } else {
            message.join(" ")
        }),
        ["set", key, value] => Ok(store.set(*key, *value).unwrap_or("(nil)".into())),
        ["get", key] => Ok(store.get(key).unwrap_or("(nil)").to_owned()),
        ["del", key] => Ok(store.del(key).unwrap_or("(nil)".into())),
        [cmd @ ("set" | "get" | "del"), tail @ ..] => {
            let actual = tail.len();
            let expected: usize = if cmd == &"set" { 2 } else { 1 };
            Err(format!(
                "Error incorrect number of arguments for {cmd}: got {actual} instead of {expected}"
            ))
        }
        _ => Err(format!("Error: '{command}' not recognized as a command")),
    }
}
