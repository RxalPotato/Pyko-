//! HTML rendering. Markup and class names match the original PHP views so the
//! existing stylesheet and artwork carry over unchanged.

use crate::content::{
    answers_for, challenge, course, lessons_for_unit, units_for_course, Lesson, RIVALS,
};
use crate::state::{App, MAX_HEARTS, REFILL_COST};

type Flash = Option<(String, bool)>;

pub fn escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn marketing_nav() -> String {
    String::from(
        "<header class=\"marketing-nav\"><a class=\"brand\" href=\"/\"><img src=\"/assets/mascot.svg\">Lingo</a><div><a class=\"text-link\" href=\"/?page=learn\">Continue learning</a></div></header>",
    )
}

fn app_nav(app: &App, page: &str) -> String {
    let nav = [
        ("learn", "Learn", "learn.svg"),
        ("leaderboard", "Leaderboard", "leaderboard.svg"),
        ("quests", "Quests", "quests.svg"),
        ("shop", "Shop", "shop.svg"),
    ];
    let initial: String = app
        .name
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default();

    let mut items = String::new();
    // The sidebar is hidden on phones, so the same links get a compact icon row.
    let mut compact = String::new();
    for (key, label, icon) in nav {
        let active = if page == key { " active" } else { "" };
        items.push_str(&format!(
            "<a class=\"nav-item{active}\" href=\"/?page={key}\"><img src=\"/assets/{icon}\">{label}</a>"
        ));
        compact.push_str(&format!(
            "<a class=\"mobile-nav-item{active}\" href=\"/?page={key}\" aria-label=\"{label}\" title=\"{label}\"><img src=\"/assets/{icon}\" alt=\"\"></a>"
        ));
    }

    format!(
        "<aside class=\"sidebar\"><a class=\"brand\" href=\"/?page=learn\"><img src=\"/assets/mascot.svg\">Lingo</a><nav>{items}</nav><div class=\"profile\"><span class=\"avatar\">{}</span><span>{}</span><form method=\"post\"><input type=\"hidden\" name=\"action\" value=\"logout\"><button title=\"Log out\">↪</button></form></div></aside><main class=\"app-main\"><div class=\"mobile-brand\"><a class=\"brand\" href=\"/?page=learn\"><img src=\"/assets/mascot.svg\">Lingo</a><nav class=\"mobile-nav\">{compact}</nav></div>",
        escape(&initial),
        escape(&app.name)
    )
}

fn layout(title: &str, app_page: Option<&str>, body: &str, app: &App, flash: &Flash) -> String {
    let mut out = String::new();
    out.push_str(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">",
    );
    out.push_str(&format!(
        "<title>{} · Lingo</title><link rel=\"icon\" href=\"/assets/mascot.svg\"><link rel=\"stylesheet\" href=\"/style.css\"></head><body>",
        escape(title)
    ));
    match app_page {
        Some(page) => out.push_str(&app_nav(app, page)),
        None => out.push_str(&marketing_nav()),
    }
    if let Some((message, is_error)) = flash {
        let kind = if *is_error { "error" } else { "success" };
        out.push_str(&format!(
            "<div class=\"flash {kind}\">{}</div>",
            escape(message)
        ));
    }
    out.push_str(body);
    match app_page {
        Some(_) => out.push_str("</main>"),
        None => out.push_str(
            "<footer class=\"marketing-footer\">Learn, practice and master new languages with Lingo.</footer>",
        ),
    }
    out.push_str("<script src=\"/app.js\"></script><script src=\"/terminal.js\"></script></body></html>");
    out
}

/// A Mac-style terminal window that runs Python in the browser (Pyodide).
fn terminal() -> String {
    String::from(
        "<section class=\"terminal\" data-terminal><div class=\"term-bar\"><span class=\"term-dot close\"></span><span class=\"term-dot min\"></span><span class=\"term-dot max\"></span><span class=\"term-title\">guest — python — 80×24</span><button type=\"button\" class=\"term-clear\">Clear</button></div><div class=\"term-body\"><div class=\"term-screen\"></div><form class=\"term-form\" autocomplete=\"off\" onsubmit=\"return false\"><span class=\"term-prompt\">&gt;&gt;&gt;&nbsp;</span><input class=\"term-input\" spellcheck=\"false\" autocapitalize=\"off\" autocorrect=\"off\" aria-label=\"Python code\" placeholder=\"พิมพ์โค้ด Python แล้วกด Enter\"></form></div><p class=\"term-hint\">ลองเขียนโค้ดของข้อนี้ดูได้เลย · Enter เพื่อรัน · จบลูป/ฟังก์ชันด้วยบรรทัดว่าง · ↑/↓ ดูประวัติ · Ctrl+L ล้างจอ</p></section>",
    )
}

fn progress_bar(percent: u32, class: &str) -> String {
    format!(
        "<div class=\"{class}\"><i style=\"width:{percent}%\"></i></div>"
    )
}

fn side_panel(app: &App) -> String {
    let mut out = String::new();
    out.push_str("<aside class=\"right-panel\"><div class=\"stats\">");
    out.push_str(&format!(
        "<a href=\"/?page=courses\"><img src=\"{}\"></a>",
        escape(app.active_course_image())
    ));
    out.push_str(&format!(
        "<span class=\"xp\"><img src=\"/assets/points.svg\">{}</span>",
        app.points
    ));
    let hearts = if app.is_pro {
        "∞".to_string()
    } else {
        app.hearts.to_string()
    };
    out.push_str(&format!(
        "<span class=\"hearts\"><img src=\"/assets/heart.svg\">{hearts}</span></div>"
    ));

    if !app.is_pro {
        out.push_str("<section class=\"box\"><h3><img src=\"/assets/unlimited.svg\"> Upgrade to Pro</h3><p>Get unlimited hearts and more!</p><a class=\"button blue block\" href=\"/?page=shop\">Upgrade today</a></section>");
    }

    out.push_str(
        "<section class=\"box\"><div class=\"section-title\"><h3>Quests</h3><a href=\"/?page=quests\">View all</a></div>",
    );
    for (goal, label) in [(20u32, "Earn 20 XP"), (50, "Earn 50 XP"), (100, "Earn 100 XP")] {
        let percent = (app.points as f64 / goal as f64 * 100.0).round().min(100.0) as u32;
        out.push_str(&format!(
            "<div class=\"mini-quest\"><img src=\"/assets/points.svg\"><div><b>{label}</b>{}</div></div>",
            progress_bar(percent, "progress")
        ));
    }
    out.push_str("</section></aside>");
    out
}

pub fn home(app: &App, flash: &Flash) -> String {
    let body = "<section class=\"hero\"><img src=\"/assets/hero.svg\" alt=\"People learning languages\"><div><h1>Learn, practice and master new languages with Lingo.</h1><a class=\"button blue wide\" href=\"/?page=learn\">Continue learning</a></div></section>";
    layout("Learn languages", None, body, app, flash)
}

pub fn not_found(app: &App, flash: &Flash) -> String {
    let body = "<section class=\"auth-card\"><h1>Page not found</h1><a class=\"button blue\" href=\"/\">Go home</a></section>";
    layout("Not found", None, body, app, flash)
}

pub fn courses(app: &App, flash: &Flash) -> String {
    let mut body = String::from(
        "<section class=\"content full\"><h1>Language Courses</h1><div class=\"course-grid\">",
    );
    for course in crate::content::COURSES {
        let chosen = if app.active_course_id == Some(course.id) {
            " chosen"
        } else {
            ""
        };
        let check = if app.active_course_id == Some(course.id) {
            "✓"
        } else {
            ""
        };
        body.push_str(&format!(
            "<form method=\"post\" class=\"course-card{chosen}\"><input type=\"hidden\" name=\"action\" value=\"course\"><input type=\"hidden\" name=\"course_id\" value=\"{}\"><button><span class=\"check\">{check}</span><img src=\"{}\"><b>{}</b></button></form>",
            course.id,
            escape(course.image),
            escape(course.title)
        ));
    }
    body.push_str("</div></section>");
    layout("Courses", Some("courses"), &body, app, flash)
}

fn lesson_node(app: &App, lesson: &Lesson, index: usize, current: Option<u32>) -> String {
    let complete = app.is_lesson_complete(lesson.id);
    let is_current = current == Some(lesson.id);
    let locked = !complete && !is_current;

    let mut classes = String::from("lesson-node");
    if complete {
        classes.push_str(" complete");
    }
    if is_current {
        classes.push_str(" current");
    }
    if locked {
        classes.push_str(" locked");
    }

    let mark = if complete { "✓" } else { "★" };
    let start = if is_current { "<em>Start</em>" } else { "" };
    let href = if locked {
        "#".to_string()
    } else {
        format!("/?page=lesson&id={}", lesson.id)
    };
    format!(
        "<a class=\"{classes}\" style=\"--shift:{}px\" href=\"{href}\" title=\"{}\">{mark}{start}</a>",
        (index % 4) * 18,
        escape(lesson.title)
    )
}

pub fn learn(app: &App, flash: &Flash) -> String {
    let active_course = app.active_course_id.and_then(course);
    let course_title = active_course.map(|c| c.title).unwrap_or("Python");
    let current = app.active_lesson_id();

    let mut body = String::from(
        "<div class=\"two-col\"><section class=\"feed\"><div class=\"feed-head\">",
    );
    body.push_str(&format!(
        "<h1>{}</h1><a href=\"/?page=lesson\" class=\"button white\">Continue</a></div>",
        escape(course_title)
    ));

    let units = app
        .active_course_id
        .map(units_for_course)
        .unwrap_or_default();
    for unit in units {
        body.push_str(&format!(
            "<section class=\"unit\"><div class=\"unit-banner\"><div><h2>{}</h2><p>{}</p></div></div><div class=\"lesson-path\">",
            escape(unit.title),
            escape(unit.description)
        ));
        for (index, lesson) in lessons_for_unit(unit.id).into_iter().enumerate() {
            body.push_str(&lesson_node(app, lesson, index, current));
        }
        body.push_str("</div></section>");
    }
    body.push_str("</section>");
    body.push_str(&side_panel(app));
    body.push_str("</div>");
    layout("Learn", Some("learn"), &body, app, flash)
}

pub fn lesson_page(app: &App, lesson_id: u32, flash: &Flash) -> Option<String> {
    let lesson = crate::content::lesson(lesson_id)?;
    let title = escape(lesson.title);
    let total_challenges = crate::content::challenges_for_lesson(lesson_id).len() as u32;

    let body = match app.next_challenge(lesson_id).and_then(challenge) {
        None => format!(
            "<section class=\"lesson-complete\"><img src=\"/assets/finish.svg\"><h1>Great job!<br>You’ve completed the lesson.</h1><p>Earned {} XP</p><a class=\"button blue\" href=\"/?page=learn\">Continue</a><form method=\"post\" style=\"display:inline-block\"><input type=\"hidden\" name=\"action\" value=\"practice\"><input type=\"hidden\" name=\"lesson_id\" value=\"{lesson_id}\"><button class=\"button outline\">Practice again</button></form>{}</section>",
            total_challenges * 10,
            terminal()
        ),
        Some(challenge) => {
            let progress = app.lesson_progress(lesson_id);
            let hearts = if app.is_pro {
                "∞".to_string()
            } else {
                app.hearts.to_string()
            };
            let mut answers = String::new();
            for (index, answer) in answers_for(challenge.id).into_iter().enumerate() {
                answers.push_str(&format!(
                    "<label><input required type=\"radio\" name=\"option_id\" value=\"{}\"><span><kbd>{}</kbd>{}</span></label>",
                    answer.id,
                    index + 1,
                    escape(answer.text)
                ));
            }
            let code = match challenge.code {
                Some(code) => format!("<pre class=\"code\"><code>{}</code></pre>", escape(code)),
                None => String::new(),
            };
            format!(
                "<section class=\"quiz\"><header><a href=\"/?page=learn\">×</a>{}<span class=\"heart-count\"><img src=\"/assets/heart.svg\">{hearts}</span></header><div class=\"question\"><h1>{}</h1>{code}<form method=\"post\"><input type=\"hidden\" name=\"action\" value=\"answer\"><input type=\"hidden\" name=\"challenge_id\" value=\"{}\"><input type=\"hidden\" name=\"lesson_id\" value=\"{lesson_id}\"><div class=\"answers\">{answers}</div><button class=\"button blue check-answer\">Check</button></form></div></section>{}",
                progress_bar(progress, "progress big"),
                escape(challenge.question),
                challenge.id,
                terminal()
            )
        }
    };

    Some(layout(&title, Some("learn"), &body, app, flash))
}

pub fn leaderboard(app: &App, flash: &Flash) -> String {
    let mut rows: Vec<(String, u32)> = RIVALS
        .iter()
        .map(|(name, points)| (name.to_string(), *points))
        .collect();
    rows.push((app.name.clone(), app.points));
    rows.sort_by(|a, b| b.1.cmp(&a.1));

    let mut ranking = String::new();
    for (index, (name, points)) in rows.iter().take(10).enumerate() {
        let initial = name
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_default();
        ranking.push_str(&format!(
            "<div><b>{}</b><span class=\"avatar\">{}</span><strong>{}</strong><span>{points} XP</span></div>",
            index + 1,
            escape(&initial),
            escape(name)
        ));
    }

    let body = format!(
        "<div class=\"two-col\"><section class=\"feed centered\"><img class=\"page-icon\" src=\"/assets/leaderboard.svg\"><h1>Leaderboard</h1><p>See where you stand among other learners in the community.</p><div class=\"ranking\">{ranking}</div></section>{}</div>",
        side_panel(app)
    );
    layout("Leaderboard", Some("leaderboard"), &body, app, flash)
}

pub fn quests(app: &App, flash: &Flash) -> String {
    let mut list = String::new();
    for (goal, label) in [
        (20u32, "Earn 20 XP"),
        (50, "Earn 50 XP"),
        (100, "Earn 100 XP"),
        (500, "Earn 500 XP"),
    ] {
        let percent = (app.points as f64 / goal as f64 * 100.0).round().min(100.0) as u32;
        list.push_str(&format!(
            "<div><img src=\"/assets/points.svg\"><section><b>{label}</b>{}<small>{} / {goal}</small></section></div>",
            progress_bar(percent, "progress"),
            app.points
        ));
    }

    let body = format!(
        "<div class=\"two-col\"><section class=\"feed centered\"><img class=\"page-icon\" src=\"/assets/quests.svg\"><h1>Quests</h1><p>Complete quests by earning points.</p><div class=\"quest-list\">{list}</div></section>{}</div>",
        side_panel(app)
    );
    layout("Quests", Some("quests"), &body, app, flash)
}

pub fn shop(app: &App, flash: &Flash) -> String {
    let (refill_class, refill_attr, refill_label) = if app.hearts >= MAX_HEARTS {
        ("button disabled", " disabled", "Full")
    } else if app.points < REFILL_COST {
        ("button disabled", " disabled", "20 XP")
    } else {
        ("button blue", "", "20 XP")
    };
    let pro_label = if app.is_pro { "Settings" } else { "Upgrade" };

    let body = format!(
        "<div class=\"two-col\"><section class=\"feed centered\"><img class=\"page-icon\" src=\"/assets/shop.svg\"><h1>Shop</h1><p>Spend your points on cool stuff.</p><div class=\"shop-list\"><div><img src=\"/assets/heart.svg\"><section><b>Refill hearts</b><small>Restore all five hearts for 20 XP.</small></section><form method=\"post\"><input type=\"hidden\" name=\"action\" value=\"refill\"><button class=\"{refill_class}\"{refill_attr}>{refill_label}</button></form></div><div><img src=\"/assets/unlimited.svg\"><section><b>Unlimited hearts</b><small>Demo version: toggle Pro access locally.</small></section><form method=\"post\"><input type=\"hidden\" name=\"action\" value=\"toggle_pro\"><button class=\"button blue\">{pro_label}</button></form></div></div></section>{}</div>",
        side_panel(app)
    );
    layout("Shop", Some("shop"), &body, app, flash)
}
