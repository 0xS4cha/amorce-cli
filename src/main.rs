mod door;
mod due;
mod list;

use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::Shell;
use list::{List, Paint, Part};
use serde_json::{Map, Value, json};
use std::io::{self, IsTerminal, Read, Write};
use std::process::ExitCode;

const LONG_ABOUT: &str = "Your Amorce list, from the terminal.\n\n<TASK> is its number in the list, a piece of its title, or the start of its id. Nothing here deletes a task, and ⌘Z in Amorce takes each change to the list back.";

#[derive(Parser)]
#[command(name = "amorce", version, about = "Your Amorce list, from the terminal", long_about = LONG_ABOUT)]
struct Cli {
    #[command(subcommand)]
    command: Option<Order>,
    #[arg(long, global = true, help = "Print what Amorce answers, as JSON")]
    json: bool,
}

#[derive(Subcommand)]
enum Order {
    #[command(about = "The places, the queue and what comes back (the default)")]
    List,
    #[command(alias = "places", about = "The three places")]
    Today,
    #[command(about = "What waits")]
    Queue,
    #[command(about = "The tasks that come back later")]
    Later,
    #[command(alias = "logbook", about = "What was finished lately")]
    Done {
        #[arg(long, default_value_t = 7, value_parser = clap::value_parser!(u16).range(0..=365), help = "How many days to look back")]
        days: u16,
    },
    #[command(about = "Look for words in titles and steps")]
    Search { text: String },
    #[command(about = "Everything about one task")]
    Show { task: String },
    #[command(about = "Add tasks at the end of the queue")]
    Add {
        #[arg(required = true, help = "One task for each title. `-` reads them from the input, one a line")]
        titles: Vec<String>,
        #[command(flatten)]
        when: When,
        #[arg(long, help = "The very first small action")]
        step: Option<String>,
    },
    #[command(group = clap::ArgGroup::new("change").required(true).multiple(true), about = "Change a task")]
    Edit {
        task: String,
        #[arg(long, group = "change")]
        title: Option<String>,
        #[arg(long, group = "change", help = "today, tomorrow, friday, +3, 2027-01-15, \"friday 14:30\", or none")]
        due: Option<String>,
        #[arg(long, group = "change", help = "daily, workdays, weekly:monday,thursday, monthly:15, or none")]
        repeat: Option<String>,
        #[arg(long, group = "change", help = "The next small action")]
        step: Option<String>,
        #[arg(long = "if", group = "change", help = "What could get in the way")]
        obstacle: Option<String>,
        #[arg(long = "then", group = "change", help = "What you will do if it does")]
        plan: Option<String>,
    },
    #[command(about = "Give a task one of the three places")]
    Place {
        task: String,
        #[arg(long, help = "Its first step, needed when it has none")]
        step: Option<String>,
    },
    #[command(about = "Send a task back to the queue")]
    Back { task: String },
    #[command(about = "Put a task at the top of the queue")]
    Top { task: String },
    #[command(about = "Check the step of a task, and say what comes next")]
    Check {
        task: String,
        #[arg(long, help = "The step after this one")]
        next: Option<String>,
    },
    #[command(about = "Finish a whole task")]
    Finish { task: String },
    #[command(about = "Start a session on a task that has a place")]
    Start {
        task: String,
        #[arg(long, value_parser = clap::value_parser!(u8).range(1..=180))]
        minutes: Option<u8>,
    },
    #[command(about = "Pause the session")]
    Pause,
    #[command(about = "Go on with the session")]
    Resume,
    #[command(about = "Print the completions of your shell")]
    Completions { shell: Shell },
}

#[derive(clap::Args)]
struct When {
    #[arg(long, conflicts_with = "repeat", help = "today, tomorrow, friday, +3, 2027-01-15 or \"friday 14:30\"")]
    due: Option<String>,
    #[arg(long, help = "daily, workdays, weekly:monday,thursday or monthly:15")]
    repeat: Option<String>,
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(text) => {
            let _ = io::stdout().write_all(text.as_bytes());
            ExitCode::SUCCESS
        }
        Err(problem) => {
            eprintln!("{problem}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<String, String> {
    let paint = Paint(io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none());
    let json = cli.json;
    let look = |parts: &[Part], days: u16| {
        let text = door::call("read_list", json!({"done_days": days}))?;
        if json { Ok(text + "\n") } else { Ok(parse(&text)?.show(parts, paint)) }
    };
    let tell = |tool: &str, arguments: Value, words: String| {
        let answer = door::call(tool, arguments)?;
        Ok(if json {
            serde_json::from_str::<Value>(&answer).unwrap_or(json!({"message": answer})).to_string()
        } else {
            words
        } + "\n")
    };
    match cli.command.unwrap_or(Order::List) {
        Order::List => look(&[Part::Places, Part::Queue, Part::Later], 0),
        Order::Today => look(&[Part::Places], 0),
        Order::Queue => look(&[Part::Queue], 0),
        Order::Later => look(&[Part::Later], 0),
        Order::Done { days } => look(&[Part::Done], days),
        Order::Search { text } => {
            if json {
                return Err("--json does not go with search. Use `amorce done --days 365 --json`, which has everything.".into());
            }
            let answer = door::call("read_list", json!({"done_days": 365}))?;
            let found = parse(&answer)?.search(&text, paint);
            if found.is_empty() { Err(format!("Nothing matches \"{text}\".")) } else { Ok(found) }
        }
        Order::Show { task } => {
            let answer = door::call("read_list", json!({"done_days": 0}))?;
            let list = parse(&answer)?;
            let task = list.find(&task)?;
            if !json {
                return Ok(task.details(paint));
            }
            let whole: Value = serde_json::from_str(&answer).map_err(|error| error.to_string())?;
            let found = ["places", "queue", "coming_back_later"]
                .iter()
                .filter_map(|part| whole[part].as_array())
                .flatten()
                .find(|other| other["id"] == task.id.as_str());
            Ok(format!("{}\n", found.unwrap_or(&Value::Null)))
        }
        Order::Add { titles, when, step } => {
            let titles = titles_from(titles)?;
            let due = when.due.map(|text| due::read(&text, today())).transpose()?;
            let tasks: Vec<_> = titles
                .iter()
                .map(|title| {
                    fields([
                        ("title", Some(title.clone())),
                        ("due", due.clone()),
                        ("repeats", when.repeat.clone()),
                        ("first_step", step.clone()),
                    ])
                })
                .collect();
            let words = if let [title] = &titles[..] {
                format!("Added: {title}")
            } else {
                format!("Added {} tasks", titles.len())
            };
            if tasks.len() > 50 {
                return Err("Fifty tasks at most in one go.".into());
            }
            tell("add_tasks", json!({"tasks": tasks}), words)
        }
        Order::Edit {
            task,
            title,
            due,
            repeat,
            step,
            obstacle,
            plan,
        } => {
            let task = find(&task)?;
            let due = due.map(|text| due::read(&text, today())).transpose()?;
            let mut arguments = fields([
                ("title", title),
                ("due", due),
                ("repeats", repeat),
                ("first_step", step),
                ("obstacle", obstacle),
                ("plan", plan),
            ]);
            arguments["id"] = json!(task.id);
            tell("edit_task", arguments, format!("Changed: {}", task.title))
        }
        Order::Place { task, step } => {
            let task = find(&task)?;
            let mut arguments = fields([("to", Some("place".into())), ("first_step", step)]);
            arguments["id"] = json!(task.id);
            tell("move_task", arguments, format!("In place: {}", task.title))
        }
        Order::Back { task } => {
            let task = find(&task)?;
            tell("move_task", json!({"id": task.id, "to": "queue"}), format!("Back in the queue: {}", task.title))
        }
        Order::Top { task } => {
            let task = find(&task)?;
            tell("move_task", json!({"id": task.id, "to": "top"}), format!("First in the queue: {}", task.title))
        }
        Order::Check { task, next } => {
            let task = find(&task)?;
            let step = task.step.clone().unwrap_or_else(|| task.title.clone());
            let checked = tell("finish", json!({"id": task.id, "what": "step"}), format!("Checked: {step}"))?;
            match next {
                Some(next) => tell("edit_task", json!({"id": task.id, "first_step": next}), format!("Checked: {step}\nNext: {next}")),
                None => Ok(checked),
            }
        }
        Order::Finish { task } => {
            let task = find(&task)?;
            tell("finish", json!({"id": task.id, "what": "task"}), format!("Finished: {}", task.title))
        }
        Order::Start { task, minutes } => {
            let task = find(&task)?;
            let mut arguments = json!({"action": "start", "id": task.id});
            if let Some(minutes) = minutes {
                arguments["minutes"] = json!(minutes);
            }
            tell("focus", arguments, format!("Started: {}", task.step.as_deref().unwrap_or(&task.title)))
        }
        Order::Pause => tell("focus", json!({"action": "pause"}), "Paused".into()),
        Order::Resume => tell("focus", json!({"action": "resume"}), "Resumed".into()),
        Order::Completions { shell } => {
            let mut out = Vec::new();
            clap_complete::generate(shell, &mut Cli::command(), "amorce", &mut out);
            String::from_utf8(out).map_err(|error| error.to_string())
        }
    }
}

fn today() -> chrono::NaiveDate {
    chrono::Local::now().date_naive()
}

fn parse(text: &str) -> Result<List, String> {
    serde_json::from_str(text).map_err(|error| format!("This version of Amorce answers in a way amorce-cli does not know: {error}"))
}

fn find(wanted: &str) -> Result<list::Task, String> {
    parse(&door::call("read_list", json!({"done_days": 0}))?)?.find(wanted).cloned()
}

fn fields<const N: usize>(pairs: [(&str, Option<String>); N]) -> Value {
    Value::Object(pairs.into_iter().filter_map(|(name, value)| Some((name.into(), json!(value?)))).collect::<Map<_, _>>())
}

fn titles_from(titles: Vec<String>) -> Result<Vec<String>, String> {
    if titles != ["-"] {
        return Ok(titles);
    }
    let mut text = String::new();
    io::stdin().read_to_string(&mut text).map_err(|error| error.to_string())?;
    let titles: Vec<_> = text.lines().map(str::trim).filter(|line| !line.is_empty()).map(String::from).collect();
    if titles.is_empty() { Err("Nothing to add.".into()) } else { Ok(titles) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_commands_hold_together() {
        Cli::command().debug_assert();
        assert!(Cli::try_parse_from(["amorce", "edit", "1"]).is_err(), "nothing to change");
        assert!(Cli::try_parse_from(["amorce", "add", "a", "--due", "today", "--repeat", "daily"]).is_err());
        assert!(Cli::try_parse_from(["amorce"]).is_ok());
    }
}
