//! Reads the log of a web server, and collects what was asked for, how long it took and what went wrong.

use std::cmp::Reverse;
use std::collections::HashMap;

const PAUSE: i64 = 30 * 60;

fn status_name(status: i64) -> Option<&'static str> {
    match status / 100 {
        2 => Some("fine"),
        3 => Some("moved"),
        4 => Some("refused"),
        5 => Some("failed"),
        _ => None,
    }
}

struct Entry<'a> {
    time: i64,
    client: &'a str,
    method: &'a str,
    path: &'a str,
    query: HashMap<&'a str, &'a str>,
    status: i64,
    outcome: &'static str,
    size: i64,
    duration: f64,
    browser: &'a str,
}

/// All requests that differ only in the numbers of their path.
#[derive(Default)]
struct Route {
    durations: Vec<f64>,
    size: i64,
    failures: i64,
}

type Counter<K> = HashMap<K, i64>;

#[derive(Default)]
struct Statistics<'a> {
    routes: HashMap<String, Route>,
    hours: [i64; 24],
    statuses: Counter<&'static str>,
    browsers: Counter<&'a str>,
    searches: Counter<String>,
    problems: Counter<&'static str>,
    visits: Counter<&'a str>,
    last_seen: HashMap<&'a str, i64>,
}

impl<'a> Statistics<'a> {
    fn add(&mut self, entry: Entry<'a>) {
        let route = self.routes.entry(format!("{} {}", entry.method, pattern(entry.path))).or_default();
        route.durations.push(entry.duration);
        route.size += entry.size;
        route.failures += (entry.status >= 500) as i64;
        self.hours[(entry.time / 3600 % 24) as usize] += 1;
        *self.statuses.entry(entry.outcome).or_default() += 1;
        *self.browsers.entry(entry.browser).or_default() += 1;
        if let Some(words) = entry.query.get("q") {
            for word in words.to_lowercase().split('+') {
                *self.searches.entry(word.to_string()).or_default() += 1;
            }
        }
        let last = self.last_seen.insert(entry.client, entry.time);
        if entry.time - last.unwrap_or(-PAUSE) >= PAUSE {
            *self.visits.entry(entry.client).or_default() += 1;
        }
    }
}

fn is_number(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn pattern(path: &str) -> String {
    let parts: Vec<&str> = path.split('/').map(|part| if is_number(part) { ":number" } else { part }).collect();
    parts.join("/")
}

fn number(text: &str) -> Result<i64, &'static str> {
    text.parse().map_err(|_| "not a number")
}

fn parse_time(text: &str) -> Result<i64, &'static str> {
    let (day, clock) = text.trim_end_matches('Z').split_once('T').ok_or("incomplete time")?;
    let mut parts = clock.split(':').map(number);
    let (Some(hours), Some(minutes), Some(seconds)) = (parts.next(), parts.next(), parts.next()) else {
        return Err("incomplete time");
    };
    let (hours, minutes, seconds) = (hours?, minutes?, seconds?);
    if hours >= 24 || minutes >= 60 || seconds >= 60 {
        return Err("impossible time");
    }
    Ok(((number(&day[day.len() - 2..])? * 24 + hours) * 60 + minutes) * 60 + seconds)
}

/// Reads a line such as `2026-03-01T08:15:30Z 10.0.0.7 "GET /items/3 HTTP/1.1" 200 512 0.031 Firefox/148.0`.
fn parse(line: &str) -> Result<Entry<'_>, &'static str> {
    const INCOMPLETE: &str = "incomplete line";
    let mut parts = line.split('"');
    let (Some(start), Some(request), Some(end)) = (parts.next(), parts.next(), parts.next()) else {
        return Err(INCOMPLETE);
    };
    let (time, client) = start.trim_end().split_once(' ').ok_or(INCOMPLETE)?;
    let mut request = request.split(' ');
    let (method, target) = request.next().zip(request.next()).ok_or(INCOMPLETE)?;
    let mut end = end.split_whitespace();
    let (Some(status), Some(size), Some(duration), Some(agent)) = (end.next(), end.next(), end.next(), end.next())
    else {
        return Err(INCOMPLETE);
    };
    let status = number(status)?;
    let outcome = status_name(status).ok_or("unknown status")?;
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    Ok(Entry {
        time: parse_time(time)?,
        client,
        method,
        path,
        query: query.split('&').filter_map(|pair| pair.split_once('=')).collect(),
        status,
        outcome,
        size: if size == "-" { 0 } else { number(size)? },
        duration: duration.parse().map_err(|_| "not a number")?,
        browser: agent.split('/').next().unwrap_or(agent),
    })
}

struct Random(i64);

impl Random {
    fn below(&mut self, limit: i64) -> i64 {
        self.0 = (self.0 * 1_103_515_245 + 12_345) % (1 << 31);
        (self.0 >> 8) % limit
    }

    fn pick(&mut self, choices: &[&'static str]) -> &'static str {
        choices[self.below(choices.len() as i64) as usize]
    }
}

const WORDS: [&str; 10] = ["Tea", "coffee", "green", "Black", "cup", "large", "milk", "organic", "sugar", "gift"];
const BROWSERS: [&str; 5] = ["Firefox/148.0", "Firefox/147.0", "Safari/26.2", "Chrome/143.0", "curl/8.17"];
const STATUSES: [&str; 20] = [
    "200", "200", "200", "200", "200", "200", "200", "200", "200", "200", "200", "200", "200", "200", "201", "304",
    "304", "404", "500", "999",
];

fn request(random: &mut Random) -> String {
    match random.below(10) {
        0 => "GET /".to_string(),
        1..=3 => format!("GET /items/{}", random.below(5000)),
        4 | 5 => {
            format!("GET /search?q={}+{}&page={}", random.pick(&WORDS), random.pick(&WORDS), random.below(5))
        }
        6 => format!("POST /items/{}/reviews", random.below(5000)),
        7 => "GET /static/style.css".to_string(),
        8 => "POST /basket".to_string(),
        _ => format!("DELETE /users/{}/sessions/{}", random.below(900), random.below(9)),
    }
}

fn generate(random: &mut Random, count: i64) -> String {
    let mut lines = vec![];
    let mut time = 0;
    for _ in 0..count {
        time += random.below(12);
        let (minutes, seconds) = (time / 60, time % 60);
        let (day, hour) = (minutes / 1440 + 1, if random.below(500) > 0 { minutes / 60 % 24 } else { 24 });
        let client = format!("10.0.{}.{}", random.below(6), random.below(250));
        let status = random.pick(&STATUSES);
        let size = if status == "304" { "-".to_string() } else { random.below(40_000).to_string() };
        let duration = (random.below(400) * random.below(400)) as f64 / 100_000.0;
        let line = format!(
            "2026-03-{day:02}T{hour:02}:{:02}:{seconds:02}Z {client} \"{} HTTP/1.1\" {status} {size} {duration:.3} {}",
            minutes % 60,
            request(random),
            random.pick(&BROWSERS)
        );
        lines.push(if random.below(300) > 0 { line } else { line[..40].to_string() });
    }
    lines.join("\n")
}

fn top<K: AsRef<str>>(counter: &Counter<K>, count: usize) -> String {
    let mut ranking: Vec<(&str, i64)> = counter.iter().map(|(name, &number)| (name.as_ref(), number)).collect();
    ranking.sort_by_key(|&(name, number)| (Reverse(number), name));
    let best: Vec<String> = ranking.iter().take(count).map(|(name, number)| format!("{name} {number}")).collect();
    best.join(", ")
}

fn main() {
    let text = generate(&mut Random(42), 400_000);
    let mut statistics = Statistics::default();
    for line in text.lines() {
        match parse(line) {
            Ok(entry) => statistics.add(entry),
            Err(problem) => *statistics.problems.entry(problem).or_default() += 1,
        }
    }
    println!(
        "{:<40}{:>7}{:>8}{:>8}{:>8}{:>8}{:>9}{:>8}",
        "route", "count", "mean", "median", "95%", "99%", "MB", "failed"
    );
    let mut routes: Vec<(String, Route)> = statistics.routes.into_iter().collect();
    routes.sort_by(|(a, x), (b, y)| y.durations.len().cmp(&x.durations.len()).then_with(|| a.cmp(b)));
    for (name, Route { mut durations, size, failures }) in routes {
        durations.sort_by(f64::total_cmp);
        let count = durations.len();
        let part = |percent: usize| durations[(count - 1) * percent / 100];
        let times = [durations.iter().sum::<f64>() / count as f64, part(50), part(95), part(99)];
        let columns: String = times.iter().map(|time| format!("{time:>8.3}")).collect();
        println!("{name:<40}{count:>7}{columns}{:>9.2}{failures:>8}", size as f64 / 1e6);
    }
    println!("answers: {}", top(&statistics.statuses, 4));
    println!("browsers: {}", top(&statistics.browsers, 4));
    println!("searches: {}", top(&statistics.searches, 5));
    println!("visits: {} and most by {}", statistics.visits.values().sum::<i64>(), top(&statistics.visits, 3));
    println!("problems: {}", top(&statistics.problems, 3));
    println!("hours: {}", statistics.hours.map(|count| count.to_string()).join(" "));
}
