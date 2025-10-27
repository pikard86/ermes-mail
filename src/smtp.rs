
pub struct Server {}
use std::net::{TcpListener, TcpStream};


impl Server {


    fn handle_client(stream: TcpStream) {
        // ...
        println!("Received client connection...");

    }
    pub fn run(&self)  -> std::io::Result<()>{
        println!("Starting SMTP Server...");
        let listener = TcpListener::bind("127.0.0.1:8080")?;

        // accept connections and process them serially
        for stream in listener.incoming() {
            Server::handle_client(stream?);
        }
        Ok(())
    }
}

