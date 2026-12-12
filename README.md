# kv

A key-value store (server and client) written to learn Rust.

## AI usage disclaimer

No AI is used for writing the Rust code: it is all written by hand. AI (Claude Code) acts as a mentor (hints and review) and helps with scripts and docs.

## Done

- [x] Single-threaded key-value storage with TCP as the transport
- [x] Simple client that sends one command and prints the reply
- [x] Multi-client server: a thread per connection, shared store behind `Arc<Mutex<_>>`

## Next

- [ ] Robust error handling: no `unwrap` panics on bad input or dropped connections
- [ ] Hold the lock only while the store is being accessed
- [ ] Tests for command handling and for concurrent clients
- [ ] Define the protocol properly (values with spaces, distinct error replies)
- [ ] Persistence: the data survives a server restart

## Maybe later

- [ ] Thread pool instead of a thread per connection
- [ ] Key expiration (TTL)
- [ ] `RwLock` or sharding, with measurements before and after
- [ ] Async server on `tokio` ([official tutorial](https://tokio.rs/tokio/tutorial/setup))
