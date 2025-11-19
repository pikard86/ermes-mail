mod smtp;

use crate::smtp::Server;

fn main() {
    let server: Server = Server {
        server_name: String::from("smtp.example.com"),
        binding_host: String::from("0.0.0.0"),
        port: 25,
    };

    server.run();
}

#[cfg(test)]
mod test {}
