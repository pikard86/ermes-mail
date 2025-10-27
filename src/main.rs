mod smtp;

use crate::smtp::Server;

fn main() {
    let server: Server = Server {
        binding_host: String::from("0.0.0.0"),
        port: 25,
    };

    server.run();
}

#[cfg(test)]
mod test {}
