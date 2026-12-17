# Testing
Most tests can be run out of the box, the only ones which can't are ignored.

The ignored ones are as follows:
- paginator style (takes a long time on it's own)
- Tests which require a server key
- Endpoint fetching

If you use to include the paginator versions but not server keys, then this command might be useful
```sh
cargo test --features=test -- --skip _paginator
```
As much as the `test` feature is optional. It has been made for tests. Tests shouldn't break without it.

# Server Keys
Using server keys whilst testing is possible. When compiling the tests, make an env variable called `server_key` with the related server-key. All tests will then use this key.

The tests will still be consedered valid with or without a server key. The github automated testing doesn't use a server key.

# Endpoint testing
The file [endpoint.sh] is designed to make sure that all endpoints and their parameters have been taken care of. Unlike cargo-ran tests, this requires [nextest](https://nexte.st) to run.

The tests can be ran outside the file, but must be done in a specific order due to requiring modifying data. Hence the reliance on a file. There does not currently exist any way
to do something similar by using native rust *without making one massive test*
