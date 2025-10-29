use ermes_mail::smtp::Server;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::thread;

const HELO_CMD: &str = "HELO";

const SERVER_HOST: &'static str = "localhost";
const SERVER_NAME: &'static str = "smtp.mail.example.com";
const SERVER_PORT: u16 = 8080;

fn setup() {
    thread::spawn(|| {
        let smtp_server: Server = Server {
            server_name: SERVER_NAME.to_string(),
            binding_host: SERVER_HOST.to_owned(),
            port: SERVER_PORT,
        };
        _ = smtp_server.run().unwrap();
    });
}

//
//S: 220 smtp.example.com ESMTP Postfix
//C: HELO relay.example.org
//S: 250 Hello relay.example.org, I am glad to meet you
//C: MAIL FROM:<bob@example.org>
//S: 250 Ok
//C: RCPT TO:<alice@example.com>
//S: 250 Ok
//C: RCPT TO:<theboss@example.com>
//S: 250 Ok
//C: DATA
//S: 354 End data with <CR><LF>.<CR><LF>
//C: From: "Bob Example" <bob@example.org>
//C: To: "Alice Example" <alice@example.com>
//C: Cc: theboss@example.com
//C: Date: Tue, 15 Jan 2008 16:02:43 -0500
//C: Subject: Test message
//C:
//C: Hello Alice.
//C: This is a test message with 5 header fields and 4 lines in the message body.
//C: Your friend,
//C: Bob
//C: .
//S: 250 Ok: queued as 12345
//C: QUIT
//S: 221 Bye
#[test]
fn should_send_initial_greeting_upon_connection() {
    setup();
    let expected_greetings = b"220 smtp.mail.example.com\r\n";
    let read_buffer = &mut [0; 27];
    read_buffer.fill(0);

    if let Ok(mut stream) = TcpStream::connect(format!("{SERVER_HOST}:{SERVER_PORT}")) {
        let read_bytes = stream.read(read_buffer).unwrap();

        assert_eq!(
            expected_greetings,
            read_buffer,
            "server response does not match the expected greetings: \"{}\", received: \"{}\"",
            String::from_utf8_lossy(expected_greetings),
            String::from_utf8_lossy(read_buffer),
        );
        //let buf = HELO_CMD.as_bytes();
        //let written_bytes = stream.write(&buf).unwrap();
        //assert_eq!(4, written_bytes);
        //println!("Sent helo command!");
    } else {
        panic!("Couldn't connect to server...");
    }
}

#[test]
fn should_respond_to_helo_command() {
    setup();
    let expected_greetings = b"250 Hello relay.example.org, I am glad to meet you\r\n";


    if let Ok(mut stream) = TcpStream::connect(format!("{SERVER_HOST}:{SERVER_PORT}")) {
        let buffer = read_line(&mut stream);
        let test = String::from_utf8_lossy(buffer.as_slice());
        println!("buffer: {test}");
        assert_eq!(
            expected_greetings.as_slice(),
            buffer,
            "server response does not match the expected greetings: \"{}\", received: \"{}\"",
            String::from_utf8_lossy(expected_greetings),
            String::from_utf8_lossy(buffer.as_slice()),
        );
        //let buf = HELO_CMD.as_bytes();
        //let written_bytes = stream.write(&buf).unwrap();
        //assert_eq!(4, written_bytes);
        //println!("Sent helo command!");
    } else {
        panic!("Couldn't connect to server...");
    }
}

fn read_line(stream: &mut TcpStream) -> Vec<u8> {
    let read_buffer = &mut [0; 1];
    read_buffer.fill(0);
    let mut end_of_line = false;
    let mut index: usize = 0;
    let mut buffer = Vec::new();

    while end_of_line == false {
        let read_bytes = stream.read(read_buffer).unwrap();
        if read_bytes > 0 {
            buffer.push(read_buffer[0]);
            index += 1;
        }
        if read_buffer[0] == '\n' as u8 || read_bytes != 1 {
            end_of_line = true;
        }
    }
    buffer
}
