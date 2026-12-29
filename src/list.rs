//! The list as Amorce describes it, how to find a task in it, and how it looks in a terminal.

use serde::Deserialize;
use std::fmt::Write;

#[derive(Deserialize, Default)]
pub struct List {
    #[serde(default)]
    pub places: Vec<Task>,
    #[serde(default)]
    pub queue: Vec<Task>,
    #[serde(default, rename = "coming_back_later")]
    pub later: Vec<Task>,
    #[serde(default)]
    pub done: Vec<Task>,
    pub session: Option<Session>,
}

#[derive(Deserialize, Default, Clone)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub step: Option<String>,
    #[serde(default)]
    pub steps_done: Vec<String>,
    pub obstacle: Option<String>,
    pub plan: Option<String>,
    pub left_at: Option<String>,
    pub due: Option<String>,
    pub repeats: Option<String>,
    pub done_at: Option<String>,
}

#[derive(Deserialize)]
pub struct Session {
    pub id: String,
    pub is_break: bool,
    pub is_paused: bool,
    pub minutes_left: i64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Places,
    Queue,
    Later,
    Done,
}

impl Part {
    fn name(self) -> &'static str {
        match self {
            Part::Places => "Places",
            Part::Queue => "Queue",
            Part::Later => "Coming back",
            Part::Done => "Done",
        }
    }

    fn empty(self) -> &'static str {
        match self {
            Part::Places => "Nothing in place. `amorce place <task> --step \"…\"` begins one.",
            Part::Queue => "Nothing is waiting.",
            Part::Later => "Nothing comes back later.",
            Part::Done => "Nothing finished in these days.",
        }
    }
}

impl List {
    fn part(&self, part: Part) -> &[Task] {
        match part {
            Part::Places => &self.places,
            Part::Queue => &self.queue,
            Part::Later => &self.later,
            Part::Done => &self.done,
        }
    }

    /// The tasks still open, in the order of their numbers.
    fn open(&self) -> impl Iterator<Item = &Task> {
        self.places.iter().chain(&self.queue).chain(&self.later)
    }

    /// By its number in the list, the start of its id, or a piece of its title.
    pub fn find(&self, wanted: &str) -> Result<&Task, String> {
        let wanted = wanted.trim();
        if wanted.is_empty() {
            return Err("Which task? Give its number, or a piece of its title.".into());
        }
        if let Ok(number) = wanted.parse::<usize>()
            && let Some(task) = number.checked_sub(1).and_then(|index| self.open().nth(index))
        {
            return Ok(task);
        }
        let lower = wanted.to_lowercase();
        let by_id: Vec<_> = self.open().filter(|task| lower.len() >= 4 && task.id.to_lowercase().starts_with(&lower)).collect();
        let by_title = || self.open().filter(|task| task.title.to_lowercase() == lower).collect::<Vec<_>>();
        let by_piece = || self.open().filter(|task| task.title.to_lowercase().contains(&lower)).collect::<Vec<_>>();
        let found = [by_id, by_title(), by_piece()].into_iter().find(|found| !found.is_empty()).unwrap_or_default();
        match found[..] {
            [task] => Ok(task),
            [] => Err(format!("No open task matches \"{wanted}\".")),
            _ => Err(format!("\"{wanted}\" matches several tasks:\n{}\nGive the number.", self.numbered(&found))),
        }
    }

    fn number(&self, task: &Task) -> Option<usize> {
        self.open().position(|other| other.id == task.id).map(|index| index + 1)
    }

    fn numbered(&self, tasks: &[&Task]) -> String {
        tasks
            .iter()
            .map(|task| format!("{:>4}  {}", self.number(task).unwrap_or(0), task.title))
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn show(&self, parts: &[Part], paint: Paint) -> String {
        let mut out = String::new();
        for (index, &part) in parts.iter().enumerate() {
            let tasks = self.part(part);
            // Alone, an empty part says so. Among others, only the places do.
            if tasks.is_empty() && parts.len() > 1 && part != Part::Places {
                continue;
            }
            if index > 0 && !out.is_empty() {
                out.push('\n');
            }
            let _ = writeln!(out, "{}", paint.bold(part.name()));
            if tasks.is_empty() {
                let _ = writeln!(out, "  {}", paint.dim(part.empty()));
            }
            for task in tasks {
                self.line(&mut out, task, part, paint);
            }
        }
        out
    }

    pub fn search(&self, text: &str, paint: Paint) -> String {
        let text = text.to_lowercase();
        let mut out = String::new();
        for part in [Part::Places, Part::Queue, Part::Later, Part::Done] {
            for task in self.part(part) {
                let words = [Some(&task.title), task.step.as_ref(), task.obstacle.as_ref(), task.plan.as_ref()];
                if words.into_iter().flatten().any(|words| words.to_lowercase().contains(&text)) {
                    self.line(&mut out, task, part, paint);
                }
            }
        }
        out
    }

    fn line(&self, out: &mut String, task: &Task, part: Part, paint: Paint) {
        let mark = match self.number(task) {
            Some(number) => format!("{number:>4}"),
            None => "   ✓".into(),
        };
        let mut notes = Vec::new();
        match part {
            Part::Done => notes.extend(task.done_at.as_deref().map(moment)),
            _ => {
                notes.extend(
                    task.due
                        .as_deref()
                        .map(|due| format!("{} {}", if part == Part::Later { "back" } else { "due" }, moment(due))),
                );
                notes.extend(task.repeats.clone());
            }
        }
        if let Some(session) = self.session.as_ref().filter(|session| session.id == task.id) {
            notes.push(session.text());
        }
        let notes = if notes.is_empty() {
            String::new()
        } else {
            format!("  {}", paint.dim(&notes.join(" · ")))
        };
        let _ = writeln!(out, "{}  {}{notes}", paint.dim(&mark), plain(&task.title));
        if part == Part::Places {
            let step = task.step.as_deref().map_or_else(|| paint.dim("what next?"), |step| paint.amber(&plain(step)));
            let _ = writeln!(out, "      → {step}");
        }
    }
}

impl Session {
    fn text(&self) -> String {
        let kind = if self.is_break { "break, " } else { "" };
        match (self.is_paused, self.minutes_left) {
            (true, left) => format!("{kind}paused, {left} min left"),
            (false, ..=0) => format!("{kind}time is up"),
            (false, left) => format!("{kind}{left} min left"),
        }
    }
}

impl Task {
    pub fn details(&self, paint: Paint) -> String {
        let mut out = format!("{}\n", paint.bold(&plain(&self.title)));
        let rows = [
            ("next step", self.step.clone()),
            ("done", (!self.steps_done.is_empty()).then(|| self.steps_done.join(", "))),
            ("if", self.obstacle.clone()),
            ("then", self.plan.clone()),
            ("left at", self.left_at.clone()),
            ("due", self.due.as_deref().map(moment)),
            ("repeats", self.repeats.clone()),
            ("id", Some(self.id.clone())),
        ];
        for (name, value) in rows {
            if let Some(value) = value {
                let _ = writeln!(out, "{}  {}", paint.dim(&format!("{name:>9}")), plain(&value));
            }
        }
        out
    }
}

fn moment(text: &str) -> String {
    text.replacen('T', " ", 1)
}

/// A title can come from anywhere. Codes in it must not drive the terminal.
fn plain(text: &str) -> String {
    text.chars().filter(|letter| !letter.is_control()).collect()
}

#[derive(Clone, Copy)]
pub struct Paint(pub bool);

impl Paint {
    fn code(self, code: &str, text: &str) -> String {
        if self.0 { format!("\x1b[{code}m{text}\x1b[0m") } else { text.into() }
    }
    pub fn bold(self, text: &str) -> String {
        self.code("1", text)
    }
    pub fn dim(self, text: &str) -> String {
        self.code("2", text)
    }
    fn amber(self, text: &str) -> String {
        self.code("33", text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> List {
        serde_json::from_str(
            r#"{"now": "2026-12-29T22:13", "free_places": 1,
            "places": [{"id": "AAAA1111-0", "title": "Slides", "since": "2026-12-29", "step": "Open the file"}, {"id": "AAAA2222-0", "title": "Bank", "since": "2026-12-29"}],
            "queue": [{"id": "1234BBBB-0", "title": "Call Lea", "since": "2026-12-29", "due": "2027-01-15T14:30"}, {"id": "CCCC-0", "title": "Call Lea back", "since": "2026-12-29"}],
            "coming_back_later": [{"id": "DDDD-0", "title": "Bins", "since": "2026-12-29", "due": "2027-01-05", "repeats": "weekly:tuesday"}],
            "done": [{"id": "EEEE-0", "title": "Rent\u001b[2J", "since": "2026-12-29", "done_at": "2026-12-29T10:00"}],
            "session": {"id": "AAAA1111-0", "is_break": false, "is_paused": false, "minutes_left": 12}}"#,
        )
        .unwrap()
    }

    #[test]
    fn finding() {
        let list = list();
        let id = |wanted: &str| list.find(wanted).map(|task| task.id.as_str());
        assert_eq!(id("1"), Ok("AAAA1111-0"));
        assert_eq!(id("5"), Ok("DDDD-0"));
        assert_eq!(id("1234"), Ok("1234BBBB-0"), "too big for a number");
        assert_eq!(id("aaaa2"), Ok("AAAA2222-0"));
        assert_eq!(id("call lea"), Ok("1234BBBB-0"), "the exact title wins");
        assert_eq!(id("back"), Ok("CCCC-0"));
        assert!(id("call").unwrap_err().contains("   4  Call Lea back"));
        assert!(id("aaaa").is_err() && id("0").is_err() && id("rent").is_err() && id(" ").is_err());
    }

    #[test]
    fn showing() {
        let all = list().show(&[Part::Places, Part::Queue, Part::Later], Paint(false));
        assert_eq!(
            all,
            "Places\n   1  Slides  12 min left\n      → Open the file\n   2  Bank\n      → what next?\n\nQueue\n   3  Call Lea  due 2027-01-15 14:30\n   4  Call Lea back\n\n\
             Coming back\n   5  Bins  back 2027-01-05 · weekly:tuesday\n"
        );
        assert_eq!(list().show(&[Part::Done], Paint(false)), "Done\n   ✓  Rent[2J  2026-12-29 10:00\n");
        assert!(List::default().show(&[Part::Places, Part::Queue], Paint(false)).starts_with("Places\n  Nothing in place."));
        assert_eq!(list().search("file", Paint(false)).lines().count(), 2);
    }
}
