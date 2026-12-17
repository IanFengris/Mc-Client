//! Turns the game's output (log4j XML or plain text) into log lines.

use chrono::{Local, TimeZone};
use serde::Serialize;

const EVENT_START: &str = "<log4j:Event";
const EVENT_END: &str = "</log4j:Event>";

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LogLine {
    pub time: String,
    pub level: String,
    pub thread: String,
    pub text: String,
}

impl LogLine {
    pub fn plain(level: &str, text: impl Into<String>) -> Self {
        Self {
            time: Local::now().format("%H:%M:%S").to_string(),
            level: level.into(),
            thread: String::new(),
            text: text.into(),
        }
    }
}

/// Collects the lines of one XML event until it is complete.
#[derive(Default)]
pub struct Parser {
    event: String,
}

impl Parser {
    pub fn push(&mut self, line: &str) -> Option<LogLine> {
        if self.event.is_empty() && !line.trim_start().starts_with(EVENT_START) {
            return (!line.trim().is_empty()).then(|| LogLine::plain("INFO", line));
        }
        self.event.push_str(line);
        self.event.push('\n');
        if !line.contains(EVENT_END) {
            return None;
        }
        let event = std::mem::take(&mut self.event);
        Some(parse_event(&event))
    }
}

fn attribute<'a>(event: &'a str, name: &str) -> &'a str {
    let marker = format!("{name}=\"");
    event
        .split_once(&marker)
        .and_then(|(_, rest)| rest.split_once('"'))
        .map_or("", |(value, _)| value)
}

fn cdata<'a>(event: &'a str, tag: &str) -> Option<&'a str> {
    let marker = format!("<log4j:{tag}><![CDATA[");
    let (_, rest) = event.split_once(&marker)?;
    rest.split_once("]]>").map(|(value, _)| value)
}

fn parse_event(event: &str) -> LogLine {
    let time = attribute(event, "timestamp")
        .parse()
        .ok()
        .and_then(|millis| Local.timestamp_millis_opt(millis).single())
        .map(|time| time.format("%H:%M:%S").to_string())
        .unwrap_or_default();
    let mut text = cdata(event, "Message").unwrap_or_default().to_string();
    if let Some(error) = cdata(event, "Throwable") {
        text.push('\n');
        text.push_str(error.trim_end());
    }
    LogLine {
        time,
        level: attribute(event, "level").to_string(),
        thread: attribute(event, "thread").to_string(),
        text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xml_events_and_plain_lines_are_read() {
        let mut parser = Parser::default();
        assert_eq!(parser.push("plain").unwrap().text, "plain");
        assert!(parser
            .push(r#"<log4j:Event level="WARN" thread="main" timestamp="0">"#)
            .is_none());
        assert!(parser.push("<log4j:Message><![CDATA[two").is_none());
        assert!(parser.push("lines]]></log4j:Message>").is_none());
        let line = parser.push("</log4j:Event>").unwrap();
        assert_eq!(
            (line.level.as_str(), line.thread.as_str()),
            ("WARN", "main")
        );
        assert_eq!(line.text, "two\nlines");
    }
}
