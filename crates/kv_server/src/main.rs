mod server;
mod store;

use server::Server;
use store::Store;

fn main() {
    let server = Server::new(Store::new());

    server.listen(3000);
}
