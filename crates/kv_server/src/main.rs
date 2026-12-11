mod server;
mod store;

use server::Server;
use store::Store;

fn main() {
    let mut store = Store::new();
    let mut server = Server::new(&mut store);
    let port = 3000;

    server.listen(port);
}
