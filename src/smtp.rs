pub struct Server {
    pub port: u16,
    pub binding_host: String,
    pub server_name: String,
}

use std::io::Write;
use std::net::{TcpListener, TcpStream};

impl Server {
    fn handle_client(&self,mut stream: TcpStream) {
        // ...
        println!("Received client connection...");

        let server_name = self.server_name.clone();
        let response = format!("220 {server_name}\r\n");

        let written_bytes = stream.write(response.as_bytes()).unwrap();
    }
    pub fn run(&self) -> std::io::Result<()> {
        println!("Starting SMTP Server...");
        let listener = TcpListener::bind(self.get_binding_address())?;
        // accept connections and process them serially
        for stream in listener.incoming() {
            self.handle_client(stream?);
        }
        Ok(())
    }

    fn get_binding_address(&self) -> String {
        let host = self.binding_host.to_owned();
        let port = self.port.to_string();
        let binding_address = format!("{host}:{port}");
        binding_address
    }
}
