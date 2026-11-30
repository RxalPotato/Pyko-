# Pyko-
python leaning app like doulingo

!! credits to this guy: @sanidhyy | duolingo-clone !!

************************************************

easily understand python
 
************************************************

!! only Thai languge version avalable !!
since i make it public sooo... build it your own stlye

*************************************************

there still some bugs :\
I dont want to fix it cuz i still have no passion :] 
- lazy guuy -
----------------------------------------------------

# How to use
----------------------------------------------------
# Lingo (Rust)

A self-contained Duolingo-style learning website rebuilt in Rust. It serves a login-free Python course with 15 Thai-language multiple-choice lessons, plus XP, hearts, progress, leaderboard, quests, a shop and a local Pro demo toggle.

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

Learner progress is stored in `storage/lingo.json` and is created on first use. Delete that file while the server is stopped to reset progress.

## Layout

- `src/main.rs` — threaded HTTP server, routing, form handling, static files
- `src/content.rs` — the course: units, lessons, questions and answer options
- `src/state.rs` — learner profile, progress rules and JSON persistence
- `src/pages.rs` — server-rendered HTML for every page
- `public/` — the unchanged stylesheet, browser script and all original artwork and audio

## Notes

- There are no accounts: every visitor shares the guest learner profile, matching the original demo.
- Payments are intentionally not connected to Stripe; the Shop's Pro button is a clearly labelled local demo toggle.
- The leaderboard lists the guest learner alongside a few sample rivals so it has something to show.



