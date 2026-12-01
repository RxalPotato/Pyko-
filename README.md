# Lingo (Rust)

A self-contained Duolingo-style learning website rebuilt in Rust. It serves a login-free Python course with 15 Thai-language lessons (3 questions each, with code samples) plus a built-in Mac-style terminal where learners can run real Python in the browser. It also has XP, hearts, progress, leaderboard, quests, a shop and a local Pro demo toggle.

The original PHP version is kept for reference in `legacy-php/`; the Rust server in `src/` is the app.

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

The server listens on `127.0.0.1` unless `BIND_ADDR` says otherwise; `BIND_ADDR=0.0.0.0 cargo run --release` makes it reachable from other machines.

Learner progress is stored in `storage/lingo.json` and is created on first use. Delete that file while the server is stopped to reset progress.

## Deploy

`Dockerfile` builds the server and serves it on port 8000, listening on all interfaces:

```bash
docker build -t lingo .
docker run -p 8000:8000 lingo
```

The `PORT` variable is honoured (`docker run -e PORT=8080 -p 8080:8080 lingo`), so hosts that inject a port work unchanged.

`render.yaml` is a [Render](https://render.com) blueprint: push this repository to GitHub, choose **New → Blueprint**, and Render builds the Dockerfile and gives you a public `https://<name>.onrender.com` link. Any other host that runs a container (Fly.io, Railway, a VPS with Docker) works the same way; a static host cannot run this app because it is a Rust server.

Progress lives in `/app/storage` inside the container. On a host without a persistent volume (including Render's free plan) it resets whenever the service restarts or redeploys; mount a volume at `/app/storage` on a VPS to keep it.

## Layout

- `src/main.rs` — threaded HTTP server, routing, form handling, static files
- `src/content.rs` — the course: units, lessons, questions and answer options
- `src/state.rs` — learner profile, progress rules and JSON persistence
- `src/pages.rs` — server-rendered HTML for every page
- `Dockerfile`, `.dockerignore`, `render.yaml` — container image and deploy blueprint
- `public/` — stylesheet, browser scripts and all original artwork and audio
- `public/terminal.js` — the lesson terminal (persistent Python session, block input, history, Clear)
- `public/pyodide/` — vendored Pyodide build so Python runs offline in the browser

## Notes

- There are no accounts: every visitor shares the guest learner profile, matching the original demo.
- Payments are intentionally not connected to Stripe; the Shop's Pro button is a clearly labelled local demo toggle.
- The leaderboard lists the guest learner alongside a few sample rivals so it has something to show.
- The terminal runs Python entirely in the browser with Pyodide (`public/pyodide`, about 13 MB). No Python install and no server execution: `input()` opens a browser prompt. The first run loads the interpreter, which takes a few seconds.
