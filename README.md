# Pyko (Rust)


python leaning app like doulingo

credits to this guy: sanidhyy | duolingo-clone
************************************************

- easily understand python
- pre view: <https://pyko.onrender.com/>

************************************************

!! only Thai languge version avalable !!

since i make it public sooo... build it your self!

*************************************************

A self-contained Duolingo-style learning website rebuilt in Rust. It serves a login-free Python course with 15 Thai-language lessons (3 questions each, with code samples) plus a built-in Mac-style terminal where learners can run real Python in the browser. It also has XP, hearts, progress, leaderboard, quests, a shop and a local Pro demo toggle.

The Rust server in `src/` is the app; it has no runtime dependency beyond the standard library and three small crates.

## Requirements

- Rust 1.75 or newer (stable)

## Run locally

```bash
cargo run --release
```

Then open `http://127.0.0.1:8000`.

To use another port, pass it as an argument or set `PORT`:

```bash
cargo run --release -- 8080
```

The server listens on `127.0.0.1` locally, and on `0.0.0.0` whenever `PORT` is set (hosts such as Render set it). `BIND_ADDR` overrides either case, e.g. `BIND_ADDR=0.0.0.0 cargo run --release`.

Learner progress is stored in `storage/lingo.json` and is created on first use. Delete that file while the server is stopped to reset progress.

## Deploy

### Render (native Rust runtime)

`render.yaml` describes the service Render runs, with no container involved:

| Setting | Value |
| --- | --- |
| Runtime | Rust (`cargo` is preinstalled) |
| Build command | `cargo build --release --locked` |
| Start command | `./target/release/lingo` |
| Health check path | `/` |
| Env vars | `BIND_ADDR=0.0.0.0` (optional; a set `PORT` already binds every interface) |

Push the repository to GitHub, then either choose **New → Blueprint** (Render reads `render.yaml`) or make a **Web Service** with the settings above. Render injects `PORT` (10000 by default) and the app prints `Lingo is running at http://0.0.0.0:10000`.

The binary resolves `public/` and `storage/` from the directory it was compiled in, so build and run both happen at the repository root — that is also why a static host cannot serve this app.

### Docker (other hosts)

`Dockerfile` builds the same binary into a Debian image on port 8000, listening on all interfaces:

```bash
docker build -t lingo .
docker run -p 8000:8000 lingo
```

`PORT` is honoured there too (`docker run -e PORT=8080 -p 8080:8080 lingo`), so container hosts such as Fly.io, Railway or a VPS work unchanged.

On any host without persistent storage (including Render's free plan) progress resets whenever the service restarts or redeploys, because `storage/lingo.json` is written inside the deployed copy of the repo. Mount a disk at that directory on a paid plan to keep it.

## Layout

- `src/main.rs` — threaded HTTP server, routing, form handling, static files
- `src/content.rs` — the course: units, lessons, questions and answer options
- `src/state.rs` — learner profile, progress rules and JSON persistence
- `src/pages.rs` — server-rendered HTML for every page
- `Dockerfile`, `.dockerignore` — image build for container hosts (Render uses the native Rust runtime)
- `render.yaml` — the Render blueprint: native Rust runtime, build and start commands
- `public/` — stylesheet, browser scripts and all original artwork and audio
- `public/terminal.js` — the lesson terminal (persistent Python session, block input, history, Clear)
- `public/pyodide/` — vendored Pyodide build so Python runs offline in the browser

## Notes

- There are no accounts: every visitor shares the guest learner profile, matching the original demo.
- Payments are intentionally not connected to Stripe; the Shop's Pro button is a clearly labelled local demo toggle.
- The leaderboard lists the guest learner alongside a few sample rivals so it has something to show.
- The terminal runs Python entirely in the browser with Pyodide (`public/pyodide`, about 13 MB). No Python install and no server execution: `input()` opens a browser prompt. The first run loads the interpreter, which takes a few seconds.

## Terms
- 1. no selling
- 2. use in good way (for education)
