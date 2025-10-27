mod smtp;

use crate::smtp::Server;


fn main() {
    const server: Server = Server {};

    server.run();

}

#[cfg(test)]
mod test {}
