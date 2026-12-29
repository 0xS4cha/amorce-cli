//! Talks to Amorce through `amorce-mcp`, the small program inside the app, one JSON message a line.
//! The app does the work, so its rules hold, ⌘Z takes changes back, and they reach the iPhone.

use serde_json::{Value, json};
use std::env;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn helper() -> Result<PathBuf, String> {
    if let Some(path) = env::var_os("AMORCE_MCP") {
        return Ok(path.into());
    }
    let inside = "Amorce.app/Contents/Helpers/amorce-mcp";
    let home = env::var_os("HOME").map(|home| PathBuf::from(home).join("Applications"));
    [Some(PathBuf::from("/Applications")), home]
        .into_iter()
        .flatten()
        .map(|folder| folder.join(inside))
        .find(|path| path.is_file())
        .ok_or_else(|| "Amorce 1.7 or later is not in the Applications folder. Get it at https://amorce.sacha-dev.me, or set AMORCE_MCP to its amorce-mcp.".into())
}

/// Runs one tool of the app, and gives the text it answers.
pub fn call(tool: &str, arguments: Value) -> Result<String, String> {
    let path = helper()?;
    let mut child = Command::new(&path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("{} does not start: {error}", path.display()))?;
    let messages = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": {"name": "amorce-cli", "version": env!("CARGO_PKG_VERSION")}}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": tool, "arguments": arguments}}),
    ];
    // Closed at the end of the block, which tells the helper that nothing else comes.
    if let Some(mut input) = child.stdin.take() {
        for message in &messages {
            writeln!(input, "{message}").map_err(|error| error.to_string())?;
        }
    }
    let output = child.stdout.take().ok_or("amorce-mcp has no output.")?;
    let answer = BufReader::new(output)
        .lines()
        .map_while(Result::ok)
        .filter_map(|line| serde_json::from_str::<Value>(&line).ok())
        .find(|message| message["id"] == 2);
    child.wait().map_err(|error| error.to_string())?;
    read(&answer.ok_or("Amorce does not answer.")?)
}

fn read(answer: &Value) -> Result<String, String> {
    if let Some(problem) = answer["error"]["message"].as_str() {
        return Err(problem.into());
    }
    let result = &answer["result"];
    let text = result["content"][0]["text"].as_str().unwrap_or_default();
    if result["isError"] != true {
        return Ok(text.into());
    }
    Err(if text.starts_with("The AI connection is off") {
        "Amorce is closed to other programs. Turn on Settings › AI › Connect an AI in the app: this command goes through the same door.".into()
    } else {
        // The app speaks to an AI there.
        text.replace("Give first_step.", "Add --step \"…\".")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers() {
        let reply = |text: &str, is_error: bool| json!({"id": 2, "result": {"content": [{"type": "text", "text": text}], "isError": is_error}});
        assert_eq!(read(&reply("fine", false)), Ok("fine".into()));
        assert_eq!(read(&reply("no", true)), Err("no".into()));
        assert!(read(&reply("The AI connection is off. The user…", true)).unwrap_err().contains("Settings › AI"));
        assert_eq!(read(&json!({"id": 2, "error": {"message": "Unknown tool"}})), Err("Unknown tool".into()));
    }
}
