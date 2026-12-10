use std::fs;
use std::io::{self, Write};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const BAR_WIDTH: usize = 90;
const TICK: Duration = Duration::from_millis(100);
const DEFAULT_BREAK_SECONDS: u64 = 5 * 60;
const STATS_FILE: &str = "pomodoro_stats.txt";
const TASKS_FILE: &str = "pomodoro_tasks.txt";

// ---------- ANSI ----------

const RESET: &str = "\x1b[0m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RED: &str = "\x1b[31m";
const CYAN: &str = "\x1b[36m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";

// ---------- System-Notification (Ubuntu) ----------

/// Warnt nur EINMAL, falls notify-send fehlt
static NOTIFY_WARNED: AtomicBool = AtomicBool::new(false);

/// Schickt eine Desktop-Benachrichtigung via notify-send.
/// Scheitert still, wenn keins installiert ist – dann bleibt
/// die Terminal-Bell als Fallback.
fn notify(title: &str, body: &str) {
    let ok = Command::new("notify-send")
        .arg(title)
        .arg(body)
        .arg("--expire-time=8000") // 8 Sekunden sichtbar
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    if !ok && !NOTIFY_WARNED.swap(true, Ordering::Relaxed) {
        eprintln!(
            "{DIM}⚠️  notify-send nicht verfügbar – sudo apt install libnotify-bin{RESET}"
        );
    }
}

// ---------- Zitate & Animation ----------

const QUOTES: [&str; 8] = [
    "Kleine Schritte, große Wege.",
    "Fokus ist die Superkraft der Produktivität.",
    "Erledige eins nach dem anderen – und gut.",
    "25 Minuten Konzentration schlagen einen Tag Ablenkung.",
    "Der beste Zeitpunkt anzufangen war gestern. Der zweite ist jetzt.",
    "Nicht perfektionistisch, sondern persistent.",
    "Jede Minute zählt – deshalb zähl sie.",
    "Ruhe ist auch Arbeit.",
];

const SPINNER: [char; 4] = ['◐', '◓', '◑', '◒'];

fn now_nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos()
}

/// Pseudo-Zufall über die Nanosekunden der Systemzeit – kein `rand` nötig
fn pick_quote() -> &'static str {
    QUOTES[(now_nanos() % QUOTES.len() as u128) as usize]
}

/// Spinner rotiert alle 5 Ticks = alle 0,5 Sekunden
fn spinner(tick: u64) -> char {
    SPINNER[((tick / 5) % SPINNER.len() as u64) as usize]
}



// ---------- Fortschrittsbalken mit 8-facher Sub-Zellen-Auflösung ----------
/// 9 Zwischenstufen pro Zelle: 0 = leer (░), 8 = volle Zelle (█)
const SUBS: [char; 9] = ['░', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];

/// Phasenfarbe (grün/gelb/rot) mit wanderndem Helligkeits-Schimmer.
/// Die Welle läuft MIT DEM TICK, nicht mit dem Fortschritt →
/// der Balken wirkt permanent "am Leben", auch bei langen Sessions.
fn work_cell(i: usize, tick: u64, progress: f64) -> String {
    let left = 1.0 - progress;
    let (r, g, b) = if left > 0.5 {
        (60, 220, 80) // grün
    } else if left > 0.2 {
        (230, 200, 60) // gelb
    } else {
        (230, 80, 70) // rot
    };
    // Schimmer: Helligkeitswelle (75 %–100 %) wandert über den Balken
    let wave = 0.75 + 0.25 * ((i as f64 * 0.35 - tick as f64 * 0.4).sin());
    format!(
        "\x1b[38;2;{};{};{}m",
        (r as f64 * wave) as u8,
        (g as f64 * wave) as u8,
        (b as f64 * wave) as u8
    )
}

/// Arbeits-Balken mit 8-facher Auflösung + Schimmer-Animation
fn build_bar(fraction: f64, tick: u64) -> String {
    let steps = (fraction.clamp(0.0, 1.0) * BAR_WIDTH as f64 * 8.0).round() as usize;
    let mut bar = String::from("│");
    for i in 0..BAR_WIDTH {
        let cell = steps.saturating_sub(i * 8).min(8);
        if cell > 0 {
            bar.push_str(&work_cell(i, tick, fraction));
            bar.push(SUBS[cell]);
            bar.push_str(RESET);
        } else {
            bar.push(' ');
        }
    }
    bar.push('│');
    bar
}


/// Pause-Balken: durchlaufender Regenbogen, driftet mit jedem Tick weiter.
fn build_break_bar(fraction: f64, tick: u64) -> String {
    let steps = (fraction.clamp(0.0, 1.0) * BAR_WIDTH as f64 * 8.0).round() as usize;
    let mut bar = String::from("│");
    for i in 0..BAR_WIDTH {
        let cell = steps.saturating_sub(i * 8).min(8);
        if cell > 0 {
            // Farbe driftet mit der Zeit weiter: volle Rotation alle 12 s
            let hue = i as f64 * 360.0 / BAR_WIDTH as f64 + tick as f64 * 3.0;
            bar.push_str(&hue_to_fg(hue));
            // bar.push_str(&hue_to_bg_dim(hue));
            bar.push(SUBS[cell]);
            bar.push_str(RESET);
        } else {
            bar.push(' ');
        }
    }
    bar.push('│');
    bar
}


/// HSL-Hue (0–360°) → RGB-Werte (gemeinsame Basis für FG und BG)
fn hue_to_rgb(hue_deg: f64) -> (u8, u8, u8) {
    let h = hue_deg.rem_euclid(360.0) / 360.0;
    let (s, l) = (0.9, 0.6);
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let channel = |t: f64| -> f64 {
        let t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 1.0 / 2.0 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (
        (channel(h + 1.0 / 3.0) * 255.0).round() as u8,
        (channel(h) * 255.0).round() as u8,
        (channel(h - 1.0 / 3.0) * 255.0).round() as u8,
    )
}

/// Helle Vordergrundfarbe (für den Block-Charakter)
fn hue_to_fg(hue_deg: f64) -> String {
    let (r, g, b) = hue_to_rgb(hue_deg);
    format!("\x1b[38;2;{r};{g};{b}m")
}

/// Abgedunkelte Hintergrundfarbe (füllt den restlichen Teil der Zelle auf)
fn hue_to_bg_dim(hue_deg: f64) -> String {
    let (r, g, b) = hue_to_rgb(hue_deg);
    format!("\x1b[48;2;{};{};{}m", r / 4, g / 4, b / 4)
}

/// Restzeit-Formatierung: unter 10 s dezimal ("7.3s"), sonst "MM:SS"
fn fmt_remaining(remaining: Duration) -> String {
    let secs_f = remaining.as_secs_f64();
    if secs_f < 10.0 {
        format!("{secs_f:.1}s")
    } else {
        format!(
            "{:02}:{:02}",
            remaining.as_secs() / 60,
            remaining.as_secs() % 60
        )
    }
}

// ---------- Dauer-Parsing ----------

/// Parst flexible Dauer-Angaben in SEKUNDEN:
///   "25"        -> 1500  (Zahl ohne Einheit = Minuten)
///   "20s"       -> 20
///   "20sek"     -> 20
///   "1m"        -> 60
///   "1m30s"     -> 90
///   "0min 20sek"-> 20
///   "1:30"      -> 90    (Minuten:Sekunden)
fn parse_duration(input: &str) -> Option<u64> {
    let input = input.trim().to_lowercase();
    if input.is_empty() {
        return None;
    }

    // Format "M:SS"
    if let Some((m, s)) = input.split_once(':') {
        let minutes: u64 = m.trim().parse().ok()?;
        let secs: u64 = s.trim().parse().ok()?;
        return Some(minutes * 60 + secs);
    }

    let chars: Vec<char> = input.chars().collect();
    let mut total: u64 = 0;
    let mut current = String::new(); // Ziffern des aktuellen Tokens
    let mut found = false;
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_ascii_digit() {
            current.push(ch);
            found = true;
            i += 1;
        } else if ch.is_alphabetic() {
            // Ganze Buchstabenfolge lesen: "m", "min", "s", "sek", ...
            let mut word = String::new();
            while i < chars.len() && chars[i].is_alphabetic() {
                word.push(chars[i]);
                i += 1;
            }
            let value: u64 = current.parse().unwrap_or(0);
            if word.starts_with('m') {
                total += value.saturating_mul(60);
            } else if word.starts_with('s') {
                total += value;
            } else {
                return None; // unbekannte Einheit
            }
            current.clear();
        } else {
            i += 1; // Leerzeichen & Co. ignorieren
        }
    }

    // Restzahl ohne Einheit := Minuten (abwärtskompatibel: "25" = 25 Min)
    if !current.is_empty() {
        total += current.parse::<u64>().ok()?.saturating_mul(60);
        found = true;
    }

    if found && total > 0 {
        Some(total)
    } else {
        None
    }
}

/// 90 -> "1:30"
fn fmt_duration(secs: u64) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

// ---------- Statistik (persistiert, Reset pro Tag) ----------

fn heute() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    format!("day-{}", secs / 86_400)
}

fn load_session_count() -> u32 {
    if let Ok(content) = fs::read_to_string(STATS_FILE) {
        let mut parts = content.trim().split('|');
        if let (Some(tag), Some(count)) = (parts.next(), parts.next()) {
            if tag == heute() {
                return count.parse().unwrap_or(0);
            }
        }
    }
    0
}

fn save_session_count(count: u32) {
    let _ = fs::write(STATS_FILE, format!("{}|{}", heute(), count));
}

// ---------- Tasks ----------

fn load_tasks() -> Vec<(String, u32)> {
    fs::read_to_string(TASKS_FILE)
        .map(|content| {
            content
                .lines()
                .filter_map(|line| {
                    // Format: count|name (Name darf '|' enthalten)
                    let mut p = line.splitn(2, '|');
                    let count = p.next()?.parse().ok()?;
                    let name = p.next()?.to_string();
                    Some((name, count))
                })
                .collect()
        })
        .unwrap_or_default()
}

fn save_tasks(tasks: &[(String, u32)]) {
    let content: String = tasks
        .iter()
        .map(|(name, count)| format!("{count}|{name}\n"))
        .collect();
    let _ = fs::write(TASKS_FILE, content);
}

/// Session für diesen Task buchen (oder neu anlegen)
fn bump_task(name: &str) {
    let mut tasks = load_tasks();
    match tasks.iter_mut().find(|(n, _)| n == name) {
        Some((_, count)) => *count += 1,
        None => tasks.push((name.to_string(), 1)),
    }
    tasks.sort_by(|a, b| b.1.cmp(&a.1)); // meiste Sessions nach oben
    save_tasks(&tasks);
}

fn show_task_top() {
    let tasks = load_tasks();
    if tasks.is_empty() {
        return;
    }
    println!("\n{BOLD}📌 Deine Tasks:{RESET}");
    for (name, count) in tasks.iter().take(5) {
        println!("   {name} {DIM}({count} Session(s)){RESET}");
    }
}

// ---------- UI-Helfer ----------

fn ask_duration() -> u64 {
    print!("🍅 Dauer [Enter = 25m | z.B. 20s, 90s, 1m30s, 0:20]: ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    match parse_duration(&input) {
        Some(secs) => secs,
        None if input.trim().is_empty() => 25 * 60,
        None => {
            println!("{DIM}Das habe ich nicht verstanden – nehme 25 Minuten.{RESET}");
            25 * 60
        }
    }
}

fn ask_break_duration() -> u64 {
    print!(
        "☕ Pauserdauer [Enter = 5m | z.B. 3m, 90s, 1m30s, 1:30]: "
    );
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    match parse_duration(&input) {
        Some(secs) => secs,
        None if input.trim().is_empty() => DEFAULT_BREAK_SECONDS,
        None => {
            println!("{DIM}Das habe ich nicht verstanden – nehme 5 Minuten.{RESET}");
            DEFAULT_BREAK_SECONDS
        }
    }
}

fn ask_task() -> String {
    print!("📌 Woran arbeitest du? [Enter = ohne Task]: ");
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

/// Ja := Antwort beginnt mit j/J/y/Y ("j", "ja", "jawohl", "yes", ...).
/// Alles andere (leer, "n", "ne", ...) := Nein.
fn ask_yes_no(prompt: &str) -> bool {
    print!("{prompt} [j/N]: ");
    io::stdout().flush().unwrap();
    let mut answer = String::new();
    io::stdin().read_line(&mut answer).unwrap();
    matches!(
        answer.trim().chars().next().map(|c| c.to_ascii_lowercase()),
        Some('j') | Some('y')
    )
}

// ---------- Arbeit ----------

fn run_pomodoro(seconds: u64, task: &str) {
    let total = Duration::from_secs(seconds);
    let start = Instant::now();
    let mut tick: u64 = 0;

    if !task.is_empty() {
        println!("{DIM}📌 Task: {task}{RESET}\n");
    }

    // Benachrichtigung beim Start
    let body = if task.is_empty() {
        format!("{} Fokus", fmt_duration(seconds))
    } else {
        format!("{} Fokus – {task}", fmt_duration(seconds))
    };
    notify("🍅 Pomodoro gestartet", &body);

    loop {
        let elapsed = start.elapsed();
        if elapsed >= total {
            break;
        }

        let remaining = total - elapsed;
        let progress = elapsed.as_secs_f64() / total.as_secs_f64();
        let bar = build_bar(progress, tick);



        // Spinner + farbiger Balken + Restzeit, alles in einer Zeile
        print!(
            "\r\x1b[K{} {bar}  {}{RESET}  ",
            spinner(tick),
            fmt_remaining(remaining)
        );
        io::stdout().flush().unwrap();

        sleep(TICK);
        tick += 1;
    }

    print!(
        "\r\x1b[K{GREEN}│{}│{RESET}  00:00\n",
        "█".repeat(BAR_WIDTH)
    );
    print!("\x07");
    println!("🎉 Pomodoro geschafft!");

    notify("🎉 Pomodoro geschafft!", "Gönn dir eine Pause.");
}

// ---------- Pause (separater Countdown, animierter Regenbogen-Verlauf) ----------

fn run_break(seconds: u64) {
    let total = Duration::from_secs(seconds);
    let start = Instant::now();
    let mut tick: u64 = 0;

    println!("\n{CYAN}{BOLD}☕ PAUSE{RESET} {DIM}– jetzt wirklich pausaieren!{RESET}\n");

    let body = format!("{} wirklich weg vom Bildschirm.", fmt_duration(seconds));
    notify("☕ Pause", &body);

    loop {
        let elapsed = start.elapsed();
        if elapsed >= total {
            break;
        }

        let remaining = total - elapsed;
        let progress = elapsed.as_secs_f64() / total.as_secs_f64();

        // Animierter Balken: Farbe fließt permanent über den Charakter
        let bar = build_break_bar(progress, tick);

        print!(
            "\r\x1b[K{} {BOLD}{bar}{RESET}  {}{RESET}  ",
            spinner(tick),
            fmt_remaining(remaining)
        );
        io::stdout().flush().unwrap();

        sleep(TICK);
        tick += 1;
    }

    // Abschluss-Balken in Pink
    print!(
        "\r\x1b[K{}│{}│{RESET}  00:00\n",
        hue_to_fg(320.0),
        "█".repeat(BAR_WIDTH)
    );
    print!("\x07");
    println!("{CYAN}☕ Pause vorbei – zurück an die Arbeit!{RESET}");

    notify("☕ Pause vorbei", "Zurück an die Arbeit!");
}

// ---------- Main ----------

fn main() {
    println!("{BOLD}🍅  Rust-Pomodoro v7  🍅{RESET}");
    println!("{DIM}\"{}\"{RESET}\n", pick_quote());

    let mut sessions = load_session_count();
    if sessions > 0 {
        println!("📊 Heute schon geschafft: {BOLD}{sessions}{RESET}\n");
    }

    // CLI-Argumente nur für die ERSTE Session (danach wird interaktiv gefragt)
    let arg_duration: Option<u64> = std::env::args().nth(1).and_then(|a| parse_duration(&a));
    let arg_task: Option<String> = std::env::args().nth(2);
    let mut first = true;

    loop {
        // --- Session-Konfiguration ---
        let seconds = if first {
            arg_duration.unwrap_or_else(ask_duration)
        } else {
            ask_duration()
        };

        // Beim ersten Lauf wird JETZT gefragt, wenn kein Task-Arg da war
        let task = if first {
            arg_task.clone().unwrap_or_else(ask_task)
        } else {
            ask_task()
        };
        first = false;

        println!("\nStarte Session: {} [Min:Sek]\n", fmt_duration(seconds));
        run_pomodoro(seconds, &task);

        // --- Zählen (nur Arbeit zählt, nicht die Pause!) ---
        sessions += 1;
        save_session_count(sessions);
        println!("{GREEN}📊 Session #{sessions} heute geschafft!{RESET}");

        if !task.is_empty() {
            bump_task(&task);
        }

        // --- Optionale Pause (Dauer jetzt einstellbar) ---
        if ask_yes_no("\n☕ Pause machen?") {
            let break_secs = ask_break_duration();
            run_break(break_secs);
        }

        // --- Weiter? ---
        if !ask_yes_no("Noch eine Session?") {
            break;
        }
        println!("\n{DIM}\"{}\"{RESET}\n", pick_quote());
    }

    show_task_top();
}

