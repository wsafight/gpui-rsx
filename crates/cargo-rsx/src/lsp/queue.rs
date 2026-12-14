use super::{
    document::Document,
    protocol::{LineIndex, apply_edits},
};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    sync::mpsc::Receiver,
    time::{Duration, Instant},
};

type Message = Result<Result<Value, String>, String>;

struct Pending {
    uri: String,
    text: String,
    lines: LineIndex,
    version: Option<i64>,
}

impl Pending {
    fn apply(&mut self, changes: &[Value], version: i64) -> Result<(), String> {
        if self.version.is_some_and(|old| old >= version) {
            return Ok(());
        }
        if changes.len() > 1 {
            let (mut text, mut lines) = (self.text.clone(), self.lines.clone());
            apply_edits(&mut text, &mut lines, changes)?;
            self.text = text;
            self.lines = lines;
        } else {
            apply_edits(&mut self.text, &mut self.lines, changes)?;
        }
        self.version = Some(version);
        Ok(())
    }
}

pub(super) fn batch(
    first: Message,
    receiver: &Receiver<Message>,
    docs: &HashMap<String, Document>,
) -> Vec<Message> {
    let deadline = Instant::now() + Duration::from_millis(60);
    let mut pending = Vec::<Pending>::new();
    let mut current = Some(first);
    for _ in 0..64 {
        let Some(Ok(Ok(message))) = &current else {
            break;
        };
        let params = &message["params"];
        let doc = &params["textDocument"];
        let Some(uri) = doc["uri"].as_str() else {
            break;
        };
        if message["method"] == "textDocument/didClose" {
            pending.retain(|item| item.uri != uri);
            break;
        }
        if message["method"] != "textDocument/didChange" {
            break;
        }
        let (Some(version), Some(changes)) =
            (doc["version"].as_i64(), params["contentChanges"].as_array())
        else {
            break;
        };
        if let Some(item) = pending.iter_mut().find(|item| item.uri == uri) {
            if item.apply(changes, version).is_err() {
                break;
            }
        } else {
            let previous = docs.get(uri);
            let mut item = Pending {
                uri: uri.to_owned(),
                text: previous.map(|doc| doc.source.clone()).unwrap_or_default(),
                lines: previous.map_or_else(|| LineIndex::new(""), |doc| doc.lines.clone()),
                version: previous.and_then(|doc| doc.version),
            };
            if item.apply(changes, version).is_err() {
                break;
            }
            if item.version == Some(version) && previous.and_then(|doc| doc.version) != item.version
            {
                pending.push(item);
            }
        }
        current = None;
        let wait = deadline
            .saturating_duration_since(Instant::now())
            .min(Duration::from_millis(8));
        if wait.is_zero() {
            break;
        }
        current = receiver.recv_timeout(wait).ok();
    }
    pending.into_iter().map(|item| {
        let mut message = json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":item.uri,"version":item.version},"contentChanges":[{}]}});
        message["params"]["contentChanges"][0]["text"] = Value::String(item.text);
        Ok(Ok(message))
    }).chain(current).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(uri: &str, version: i64, start: usize, end: usize, text: &str) -> Message {
        Ok(Ok(
            json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":version},"contentChanges":[{"range":{"start":{"line":0,"character":start},"end":{"line":0,"character":end}},"text":text}]}}),
        ))
    }

    #[test]
    fn coalesces_per_document_until_save_and_cancels_close() {
        let (sender, receiver) = std::sync::mpsc::channel();
        for next in [
            change("b", 1, 0, 0, "b"),
            change("a", 2, 2, 2, "!"),
            change("a", 1, 0, 0, "stale"),
            Ok(Ok(
                json!({"method":"textDocument/didSave","params":{"textDocument":{"uri":"a"}}}),
            )),
            Ok(Ok(
                json!({"method":"textDocument/didClose","params":{"textDocument":{"uri":"a"}}}),
            )),
        ] {
            sender.send(next).unwrap();
        }
        let messages = batch(change("a", 1, 0, 0, "😀"), &receiver, &HashMap::new());
        assert_eq!(messages.len(), 3);
        let first = messages[0].as_ref().unwrap().as_ref().unwrap();
        assert_eq!(first["params"]["contentChanges"][0]["text"], "😀!");
        assert_eq!(first["params"]["textDocument"]["version"], 2);
        let messages = batch(change("a", 3, 0, 0, "x"), &receiver, &HashMap::new());
        assert_eq!(messages.len(), 1);
        assert_eq!(
            messages[0].as_ref().unwrap().as_ref().unwrap()["method"],
            "textDocument/didClose"
        );
    }

    #[test]
    fn invalid_edit_preserves_prior_valid_batch_and_error_notification() {
        let (sender, receiver) = std::sync::mpsc::channel();
        sender.send(change("a", 2, 1, 2, "bad")).unwrap();
        let messages = batch(change("a", 1, 0, 0, "😀"), &receiver, &HashMap::new());
        assert_eq!(messages.len(), 2);
        assert_eq!(
            messages[0].as_ref().unwrap().as_ref().unwrap()["params"]["contentChanges"][0]["text"],
            "😀"
        );
    }
}
