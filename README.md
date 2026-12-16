# Sivka

[![CI status](https://github.com/kuznetsss/sivka/actions/workflows/ci.yml/badge.svg)](https://github.com/kuznetsss/sivka/actions/workflows/ci.yml)
[![Crates audit](https://github.com/kuznetsss/sivka/actions/workflows/audit.yml/badge.svg)](https://github.com/kuznetsss/sivka/actions/workflows/audit.yml)
[![Test coverage](https://codecov.io/gh/kuznetsss/sivka/graph/badge.svg?token=NBUAOGLWUH)](https://codecov.io/gh/kuznetsss/sivka)

Sivka is a daemon providing a JSON-RPC API to spawn and manage processes.
As a daemon it detaches execution from the client allowing the spawned process to run even if the client is down.

It is created as a companion for Neovim but it doesn't have anything specific for Neovim. Sivka can be used as a general purpose terminal multiplexer with an API.

> [!WARNING]
> Sivka is still under development. There could be bugs, API-breaking changes, and any other sort of instability.

## Installation

Requirements:
- Linux or macOS (Windows is not supported)
- Rust 1.100 or newer

For now cargo is the easiest way to install sivka:

```bash
cargo install --git https://github.com/kuznetsss/sivka
```

## Usage

Only one parameter - unix socket path is required to start sivka, e.g.:
```shell
sivka --unix-socket-path /tmp/sivka_socket
```
Once sivka is started it will listen for unix socket connections.
See [API doc](docs/API.md) on how to interact with sivka.

Press `Ctrl-C` or send `SIGINT` to start graceful shutdown (shutting down all the running tasks before exiting sivka itself).
Second `Ctrl-C` (or `SIGINT`) will force sivka to exit immediately.

Use `--help` flag to see all the available options.

## Features

- Sivka is a daemon - tasks keep running after client disconnects
- (Not implemented yet) PTY is allocated for each task - spawned command sees a real terminal
- output capture - each task output is captured into a ring buffer (by default sivka keeps last 10 000 lines)
- streaming JSON-RPC API - clients subscribe to live output and exit notifications over a unix socket
- list of tasks - clients can get a list of running or recently finished processes

## JSON-RPC API

API is documented in [docs/API.md](docs/API.md).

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
- Tasks chains
- Limit log file size
- Add suggestion module (history, runnables, tasks.json)
- Output search/filter
- TCP sockets support

## Acknowledgments

- [pty-process](https://docs.rs/pty-process/latest/pty_process/) crate for an example of how to open ptys using [rustix](https://docs.rs/rustix/latest/rustix/)

## Name explanation

Sivka (or Sivka-Burka) is a magic horse from Russian folklore (see the [fairy tale](https://en.wikipedia.org/wiki/Sivko-Burko) on Wikipedia). It appears when summoned and helps with problems.
