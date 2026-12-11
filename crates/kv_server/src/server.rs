use crate::store::Store;

use std::{
    io::{BufRead, BufReader, Write},
    net::{TcpListener, TcpStream},
    result::Result,
};

pub struct Server<'a> {
    store: &'a mut Store,
}

impl<'a> Server<'a> {
    pub fn new(store: &'a mut Store) -> Server<'a> {
        Server { store }
    }

    pub fn listen(&mut self, port: u16) {
        println!("[RUNNING] Server started listening port {}...", port);

        let listener = TcpListener::bind(format!("127.0.0.1:{port}")).unwrap();

        for stream in listener.incoming() {
            self.handle_request(stream.unwrap());
        }
    }

    fn handle_request(&mut self, mut tcp_stream: TcpStream) {
        let mut reader = BufReader::new(tcp_stream.try_clone().unwrap());

        let mut line = String::new();
        loop {
            line.clear();

            if reader.read_line(&mut line).unwrap() == 0 {
                break;
            }

            let command = line.trim();
            eprint!("[DEBUG] Command received: {command}, ");
            let result = self.handle_command(command);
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

    fn handle_command(&mut self, command: &str) -> Result<String, String> {
        let command_parts: Vec<&str> = command.split_whitespace().collect();
        match command_parts.as_slice() {
            ["ping", message @ ..] => Ok(if message.is_empty() {
                "pong".into()
            } else {
                message.join(" ")
            }),
            ["set", key, value] => Ok(self.store.set(*key, *value).unwrap_or("(nil)".into())),
            ["get", key] => Ok(self.store.get(key).unwrap_or("(nil)").to_owned()),
            ["del", key] => Ok(self.store.del(key).unwrap_or("(nil)".into())),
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
}
