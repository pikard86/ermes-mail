use ermes_mail::smtp::Server;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread;

const HELO_CMD: &str = "HELO";

const SERVER_HOST: &'static str = "localhost";
const SERVER_PORT: u16 = 8080;

fn setup() {
    thread::spawn(|| {
        let smtp_server: Server = Server {
            binding_host: SERVER_HOST.to_owned(),
            port: SERVER_PORT,
        };
        _ = smtp_server.run().unwrap();
    });
}

#[test]
fn should_respond_to_helo_command() {
    setup();
    let buf = HELO_CMD.as_bytes();
    let binding_address = format!("{SERVER_HOST}:{SERVER_PORT}");
    if let Ok(mut stream) = TcpStream::connect(binding_address) {
        println!("Connected to the server!");
        let written_bytes = stream.write(&buf).unwrap();
        assert_eq!(4, written_bytes);
        println!("Sent helo command!");

        let read_buffer: &mut [u8; 256] = &mut [0; 256];
        read_buffer.fill(46);
        let read_bytes = stream.read(read_buffer).unwrap();

        println!("Received server response size:{}, body:{}", read_bytes,  String::from_utf8(Vec::from(read_buffer)).unwrap());
        assert_eq!(7, read_bytes);
    } else {
        panic!("Couldn't connect to server...");
    }
}
