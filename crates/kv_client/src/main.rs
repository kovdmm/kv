use std::{
    env::args,
    io::{BufRead, BufReader, Write},
    net::{Shutdown, TcpStream},
    process::exit,
};

use itertools::Itertools;

fn main() {
    let args: Vec<String> = args().collect();

    if args.len() == 1 || args.iter().any(|a| a == "--help" || a == "-h") {
        let executable = args.first().unwrap();
        println!(
            "
Usage: {executable} <command> <key> [<value>]"
        );
        return;
    }

    let command = args.iter().skip(1).join(" ");
    let mut stream = TcpStream::connect("localhost:3000").unwrap();
    writeln!(stream, "{command}").unwrap();

    let mut reader = BufReader::new(&stream);
    let mut result = String::new();
    reader.read_line(&mut result).unwrap();

    print!("{result}");

    let _ = stream.shutdown(Shutdown::Both); // close stream

    match result.starts_with("Error") {
        true => exit(1),
        _ => exit(0),
    }
}
