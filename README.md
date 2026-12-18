# Sivka

[![CI status](https://github.com/kuznetsss/sivka/actions/workflows/ci.yml/badge.svg)](https://github.com/kuznetsss/sivka/actions/workflows/ci.yml)
[![Crates audit](https://github.com/kuznetsss/sivka/actions/workflows/audit.yml/badge.svg)](https://github.com/kuznetsss/sivka/actions/workflows/audit.yml)
[![Test coverage](https://codecov.io/gh/kuznetsss/sivka/graph/badge.svg?token=NBUAOGLWUH)](https://codecov.io/gh/kuznetsss/sivka)

Sivka is a daemon providing a JSON-RPC API to spawn and manage processes.
As a daemon it detaches execution from the client, allowing the spawned process to run even if the client is down.

It was created as a companion for Neovim but it doesn't have anything specific for Neovim.
Sivka can be used as a general-purpose headless command runner (and hopefully soon a terminal multiplexer) controlled by an API.

> [!WARNING]
> Sivka is still under development. There could be bugs, API-breaking changes, and any other sort of instability.

## Installation

Requirements:
- Linux or macOS (Windows is not supported)
- Rust 1.100 or newer

For now cargo is the easiest way to install sivka:

```bash
cargo install sivka --version 0.3.0-dev
```

## Usage

The only required parameter to start sivka is unix socket path, e.g.:
```shell
sivka --unix-socket-path /tmp/sivka_socket
```
Once sivka is started it will listen for unix socket connections.

For example, start a task from another terminal using `nc` (`sleep` keeps the connection open long enough to receive the output):
```shell
body='{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "task.start",
  "params": { "executable": "echo", "args": ["hello"] }
}'
{ printf 'Content-Length: %d\r\n\r\n%s' "${#body}" "$body"; sleep 1; } \
  | nc -U /tmp/sivka_socket
```

Sivka responds with the id of the new task, then sends its output and exit code as notifications
(`Content-Length` headers are omitted here):
```json
{"jsonrpc":"2.0","id":1,"result":{"task_id":0}}
{"jsonrpc":"2.0","method":"task.output","params":{"task_id":0,"line":"hello\n","line_number":0}}
{"jsonrpc":"2.0","method":"task.exit","params":{"task_id":0,"exit_code":0,"signal":null}}
```

See [API doc](docs/API.md) for all the available requests and notifications.

Press `Ctrl-C`, send `SIGINT` or `SIGTERM` to start graceful shutdown (shutting down all the running tasks before exiting sivka itself).
Second `Ctrl-C` (or `SIGINT`) will force sivka to exit immediately. Second `SIGTERM` does nothing.

Use `--help` flag to see all the available options.

## Features

- sivka is a daemon - tasks keep running after client disconnects
- full task control - start, send input, send signal
- notification control - subscribe to output lines and exit notifications
- output capture - each task's output is captured into a ring buffer (by default sivka keeps the last 10 000 lines) and clients can fetch it for both running and recently finished tasks
- list of tasks - clients can get a list of running or recently finished processes
- automatic shutdown - (opt-in) sivka will exit after some time if no client is connected and no task is running

## JSON-RPC API

API is documented in [docs/API.md](docs/API.md).

## Clients

- [sivka.nvim](https://github.com/kuznetsss/sivka.nvim) - Neovim plugin to run tasks using sivka

## Why it exists

A few reasons:
- I was curious to try applying the idea of LSP to task running
- I didn't like any existing Neovim code runners and I wanted to shift as much logic as possible from Lua to Rust

## Roadmap

`0.4.0`:
- [ ] Implement different task type PtyTask:
  - It should render screen from stream of bytes from pty using (libghostty-vt or vt100)
  - Share screen state via watch channel
  - Each subscriber calculates diff and sends it to the client
- [ ] For piped task reading should be similar to pty_reader:
      after child process finished drain buffers until got blocking and exit.
      This will prevent sivka from hanging on detached grand child processes
      but it will stop capturing detached process' output
- [ ] Separate stdout and stderr in output notifications and in `OutputBuffer`
- [ ] Unit tests for `application`

Future ideas:
- Task chains
- Limit log file size
- Add suggestion module (history, runnables, tasks.json)
- Output search/filter
- TCP sockets support

## Acknowledgments

- [pty-process](https://docs.rs/pty-process/latest/pty_process/) crate for an example of how to open ptys using [rustix](https://docs.rs/rustix/latest/rustix/)

## Name explanation

Sivka (or Sivka-Burka) is a magic horse from Russian folklore (see the [fairy tale](https://en.wikipedia.org/wiki/Sivko-Burko) on Wikipedia). It appears when summoned and helps with problems.
