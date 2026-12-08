//! Lingo — a small Duolingo-style web app served with Rust.
//!
//! Routes mirror the original PHP app (`/?page=...`), state lives in
//! `storage/lingo.json`, and the unchanged front-end assets are served from
//! `public/`.

mod content;
mod pages;
mod state;

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread;

use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

use state::App;

type Reply = Response<Box<dyn Read + Send>>;

fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let port: u16 = std::env::args()
        .skip(1)
        .find_map(|arg| arg.parse().ok())
        .or_else(|| std::env::var("PORT").ok().and_then(|p| p.parse().ok()))
        .unwrap_or(8000);

    // Loopback by default (safe on a laptop). Public hosts inject PORT and sit
    // behind a proxy that connects over the container network, so a set PORT
    // means we must listen on every interface; BIND_ADDR still overrides both.
    let bind = std::env::var("BIND_ADDR").unwrap_or_else(|_| {
        match std::env::var_os("PORT") {
            Some(_) => "0.0.0.0".to_string(),
            None => "127.0.0.1".to_string(),
        }
    });

    let app = Arc::new(Mutex::new(App::load(data_path())));
    let server = Server::http((bind.as_str(), port))?;
    println!("Lingo is running at http://{bind}:{port}");

    for request in server.incoming_requests() {
        let app = Arc::clone(&app);
        thread::spawn(move || handle(request, &app));
    }
    Ok(())
}

fn data_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("storage")
        .join("lingo.json")
}

fn public_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("public")
}

fn handle(mut request: Request, app: &Mutex<App>) {
    pages::set_origin(request_origin(&request));
    let url = request.url().to_string();
    let (path, query) = match url.split_once('?') {
        Some((path, query)) => (path, query),
        None => (url.as_str(), ""),
    };

    if request.method() == &Method::Post {
        let mut body = String::new();
        let _ = request
            .as_reader()
            .take(1_048_576)
            .read_to_string(&mut body);
        let location = post_action(&body, app);
        let _ = request.respond(redirect(&location));
        return;
    }

    if path != "/" {
        if let Some(reply) = static_file(path) {
            let _ = request.respond(reply);
            return;
        }
    }

    let page = param(query, "page").unwrap_or_default();
    let lesson_id = param(query, "id").and_then(|value| value.parse::<u32>().ok());

    let reply = render(&page, lesson_id, app);
    let _ = request.respond(reply);
}

fn render(page: &str, lesson_id: Option<u32>, app: &Mutex<App>) -> Reply {
    let mut app = app.lock().unwrap_or_else(|poison| poison.into_inner());
    let flash = app.take_flash();

    match page {
        "" | "home" => html(200, pages::home(&app, &flash)),
        // The original build is login-free; every visitor is the guest learner.
        "login" | "signup" => redirect("/"),
        "courses" => html(200, pages::courses(&app, &flash)),
        "learn" => {
            if app.active_course_id.is_none() {
                redirect("/?page=courses")
            } else {
                html(200, pages::learn(&app, &flash))
            }
        }
        "lesson" => {
            if app.active_course_id.is_none() {
                return redirect("/?page=courses");
            }
            let id = lesson_id.or_else(|| app.active_lesson_id());
            match id.and_then(|id| pages::lesson_page(&app, id, &flash)) {
                Some(body) => html(200, body),
                None => redirect("/?page=learn"),
            }
        }
        "skip" => {
            if app.active_course_id.is_none() {
                return redirect("/?page=courses");
            }
            match lesson_id.and_then(|id| pages::skip_test(&app, id, &flash)) {
                Some(body) => html(200, body),
                // Nothing to test out of: the lesson is done or unknown.
                None => redirect("/?page=learn"),
            }
        }
        "leaderboard" | "quests" | "shop" => {
            if app.active_course_id.is_none() {
                return redirect("/?page=courses");
            }
            let body = match page {
                "leaderboard" => pages::leaderboard(&app, &flash),
                "quests" => pages::quests(&app, &flash),
                _ => pages::shop(&app, &flash),
            };
            html(200, body)
        }
        _ => html(404, pages::not_found(&app, &flash)),
    }
}

/// Applies a form submission and returns where to redirect afterwards.
fn post_action(body: &str, app: &Mutex<App>) -> String {
    let action = param(body, "action").unwrap_or_default();
    let mut app = app.lock().unwrap_or_else(|poison| poison.into_inner());

    match action.as_str() {
        "answer" => {
            let lesson_id = param(body, "lesson_id")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or_default();
            let challenge_id = param(body, "challenge_id")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or_default();
            let option_id = param(body, "option_id")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or_default();

            let correct = content::answer_for(challenge_id, option_id)
                .map(|answer| answer.correct)
                .unwrap_or(false);

            if correct {
                if app.completed.insert(challenge_id) {
                    app.points += 10;
                }
                app.set_flash("Nicely done! +10 XP", false);
            } else if !app.is_pro && app.hearts > 0 {
                app.hearts -= 1;
                app.set_flash("Try again — one heart used.", true);
            } else {
                app.set_flash("Try again.", true);
            }
            app.save();
            format!("/?page=lesson&id={lesson_id}")
        }
        "skip" => {
            let lesson_id = param(body, "lesson_id")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or_default();
            let questions = content::skip_test_challenges(lesson_id);
            // Only the next lesson in the path can be skipped, so a forged form
            // cannot complete a lesson the learner cannot reach.
            if questions.is_empty() || app.skip_target_id() != Some(lesson_id) {
                return "/?page=learn".to_string();
            }

            let total = questions.len() as u32;
            let need = content::skip_pass_mark(total as usize) as u32;
            let correct = questions
                .iter()
                .filter(|challenge| {
                    param(body, &format!("answer_{}", challenge.id))
                        .and_then(|value| value.parse::<u32>().ok())
                        .and_then(|option| content::answer_for(challenge.id, option))
                        .map(|answer| answer.correct)
                        .unwrap_or(false)
                })
                .count() as u32;
            let percent = correct * 100 / total;

            if correct >= need {
                let newly = app.complete_lesson(lesson_id) as u32;
                app.points += newly * 10;
                app.set_flash(
                    format!("สอบผ่าน! ตอบถูก {correct}/{total} ({percent}%) — ผ่านไปบทถัดไปแล้ว"),
                    false,
                );
                app.save();
                "/?page=learn".to_string()
            } else {
                app.set_flash(
                    format!("ยังไม่ผ่าน: ตอบถูก {correct}/{total} ({percent}%) ต้องได้ {need}/{total} ข้อ (80%)"),
                    true,
                );
                format!("/?page=skip&id={lesson_id}")
            }
        }
        "practice" => {
            let lesson_id = param(body, "lesson_id")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or_default();
            if content::lesson(lesson_id).is_some() {
                app.reset_lesson(lesson_id);
                app.set_flash("Lesson reset — try the questions again.", false);
                app.save();
            }
            format!("/?page=lesson&id={lesson_id}")
        }
        "refill" => {
            if app.hearts < state::MAX_HEARTS && app.points >= state::REFILL_COST {
                app.hearts = state::MAX_HEARTS;
                app.points -= state::REFILL_COST;
                app.set_flash("Your hearts are full again.", false);
            } else {
                app.set_flash("You need 20 XP and at least one missing heart.", true);
            }
            app.save();
            "/?page=shop".to_string()
        }
        "toggle_pro" => {
            app.is_pro = !app.is_pro;
            app.set_flash("Demo Pro status updated.", false);
            app.save();
            "/?page=shop".to_string()
        }
        "course" => {
            if let Some(id) = param(body, "course_id").and_then(|v| v.parse::<u32>().ok()) {
                if content::course(id).is_some() {
                    app.active_course_id = Some(id);
                    app.save();
                }
            }
            "/?page=learn".to_string()
        }
        "logout" => "/".to_string(),
        _ => "/".to_string(),
    }
}

fn redirect(location: &str) -> Reply {
    Response::empty(StatusCode(303))
        .with_header(header("Location", location))
        .boxed()
}

fn html(status: u16, body: String) -> Reply {
    Response::from_string(body)
        .with_status_code(StatusCode(status))
        .with_header(header("Content-Type", "text/html; charset=utf-8"))
        .boxed()
}

fn header(name: &str, value: &str) -> Header {
    Header::from_bytes(name.as_bytes(), value.as_bytes()).expect("valid header")
}

fn static_file(path: &str) -> Option<Reply> {
    let relative = path.trim_start_matches('/');
    if relative.is_empty() || relative.split('/').any(|part| part == "..") {
        return None;
    }
    let base = public_dir();
    let file = base.join(relative);
    let bytes = std::fs::read(&file).ok()?;
    Some(
        Response::from_data(bytes)
            .with_header(header("Content-Type", mime_for(&file)))
            .with_header(header("Cache-Control", cache_control(relative)))
            .boxed(),
    )
}

/// Artwork and the vendored Pyodide runtime (~13 MB) never change between
/// deploys unless we bump them, so browsers may keep them for a year. The
/// hand-written JS/CSS at the root of `public/` stays revalidated so edits
/// show up immediately.
fn cache_control(relative: &str) -> &'static str {
    if relative.starts_with("pyodide/") || relative.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    }
}

/// Public origin of the current request, for absolute URLs in link-preview
/// metadata. `Host` is client supplied, so only hostname characters survive.
fn request_origin(request: &Request) -> String {
    let header_value = |name: &str| {
        request
            .headers()
            .iter()
            .find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name))
            .map(|h| h.value.as_str().trim().to_string())
    };

    let host: String = header_value("Host")
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | ':' | '[' | ']'))
        .collect();
    if host.is_empty() {
        return String::new();
    }

    let local = host.starts_with("127.0.0.1") || host.starts_with("localhost");
    let scheme = match header_value("X-Forwarded-Proto") {
        Some(proto) if proto.eq_ignore_ascii_case("http") => "http",
        Some(proto) if proto.eq_ignore_ascii_case("https") => "https",
        _ if local => "http",
        _ => "https",
    };
    format!("{scheme}://{host}")
}

fn mime_for(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "wasm" => "application/wasm",
        "zip" => "application/zip",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "ico" => "image/x-icon",
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        "json" => "application/json",
        _ => "application/octet-stream",
    }
}

/// `application/x-www-form-urlencoded` lookup (also used for query strings).
fn param(input: &str, key: &str) -> Option<String> {
    input.split('&').find_map(|pair| {
        let (name, value) = pair.split_once('=')?;
        if url_decode(name) == key {
            Some(url_decode(value))
        } else {
            None
        }
    })
}

fn url_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let hex = &input[index + 1..index + 3];
                match u8::from_str_radix(hex, 16) {
                    Ok(byte) => {
                        out.push(byte);
                        index += 3;
                    }
                    Err(_) => {
                        out.push(bytes[index]);
                        index += 1;
                    }
                }
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
