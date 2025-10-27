use ermes_mail::smtp::Server;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread;

const smtp_server: Server = Server {};

fn setup() {
    thread::spawn(|| _ = smtp_server.run().unwrap());
}

#[test]
fn should_respond_to_helo_command() {
    setup();
    let _command = String::from("HELO");
    let buf: [u8; 3] = ['a' as u8, ' ' as u8, ' ' as u8];

    if let Ok(mut stream) = TcpStream::connect("127.0.0.1:8080") {
        println!("Connected to the server!");
        stream.write(&buf).unwrap();

        println!("Sent helo command!");
    } else {
        panic!("Couldn't connect to server...");
    }
}
