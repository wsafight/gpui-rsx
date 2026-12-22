//! A synchronous stdio LSP server with incremental text sync and macro-body reuse.
mod document;
mod features;
mod markup;
mod protocol;
mod queue;
mod refactor;

use document::{Document, diagnostics};
use gpui_rsx_tools::components::ComponentIndex;
use protocol::{apply_content_changes, read, send, uri_path};
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    io::{self, Write},
};

pub fn run() -> Result<(), String> {
    let (sender, receiver) = std::sync::mpsc::sync_channel(64);
    std::thread::spawn(move || {
        let mut input = io::BufReader::new(io::stdin().lock());
        loop {
            match read(&mut input) {
                Ok(Some(message)) => {
                    if sender.send(Ok(message)).is_err() {
                        break;
                    }
                }
                Ok(None) => break,
                Err(error) => {
                    let _ = sender.send(Err(error));
                    break;
                }
            }
        }
    });
    let mut out = io::stdout().lock();
    let mut docs: HashMap<String, Document> = HashMap::new();
    let mut index = ComponentIndex::new();
    let mut initialized = false;
    let mut shutdown = false;
    let mut watch_files = false;
    while let Ok(first) = receiver.recv() {
        let (pending, next) = queue::batch(first, &receiver, &docs);
        for edit in pending {
            let changed_defs = update_index_for_uri(&mut index, &edit.uri, &edit.text);
            let external = visible_external(&index, &edit.uri, &edit.text);
            let document = match docs.get(&edit.uri) {
                Some(previous) => previous.updated_with_external(edit.text, edit.lines, &external),
                None => Document::new_with_external(&edit.uri, &edit.text, &external),
            };
            let changed_uri = edit.uri.clone();
            publish(&mut out, &mut docs, edit.uri, edit.version, document)?;
            if changed_defs {
                refresh_dependents(&mut out, &mut docs, &index, &changed_uri)?;
            }
            gpui_rsx_tools::release_span_memory();
        }
        if let Some(message) = next {
            let result = handle(
                message?,
                &mut out,
                &mut docs,
                &mut index,
                &mut initialized,
                &mut shutdown,
                &mut watch_files,
            );
            // Nothing kept across messages holds a span, so the per-thread source map that
            // `span-locations` parsing fills can be dropped; otherwise it grows on every edit.
            gpui_rsx_tools::release_span_memory();
            match result? {
                Flow::Continue => {}
                Flow::Exit(result) => return result,
            }
        }
    }
    Ok(())
}

enum Flow {
    Continue,
    Exit(Result<(), String>),
}

fn publish(
    out: &mut impl Write,
    docs: &mut HashMap<String, Document>,
    uri: String,
    version: Option<i64>,
    mut document: Document,
) -> Result<(), String> {
    document.version = version;
    send(
        out,
        json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":version,"diagnostics":diagnostics(&document)}}),
    )?;
    docs.insert(uri, document);
    Ok(())
}

fn visible_external(
    index: &ComponentIndex,
    uri: &str,
    source: &str,
) -> Vec<gpui_rsx_tools::components::Component> {
    let path = uri_path(uri);
    index
        .visible_components(path.as_deref(), source)
        .into_iter()
        .map(|(_, _, comp)| comp)
        .collect()
}

fn update_index_for_uri(index: &mut ComponentIndex, uri: &str, source: &str) -> bool {
    let Some(path) = uri_path(uri) else {
        return false;
    };
    let before = index.visible_components(Some(&path), "");
    index.update_file(path.clone(), source);
    let after = index.visible_components(Some(&path), "");
    before != after
}

fn refresh_dependents(
    out: &mut impl Write,
    docs: &mut HashMap<String, Document>,
    index: &ComponentIndex,
    changed_uri: &str,
) -> Result<(), String> {
    let uris: Vec<_> = docs
        .keys()
        .filter(|uri| uri.as_str() != changed_uri)
        .cloned()
        .collect();
    for uri in uris {
        if let Some(document) = docs.get(&uri) {
            let external = visible_external(index, &uri, &document.source);
            let lines = document.lines.clone();
            let refreshed =
                document.updated_with_external(document.source.clone(), lines, &external);
            let diags = diagnostics(&refreshed);
            let version = refreshed.version;
            docs.insert(uri.clone(), refreshed);
            send(
                out,
                json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"version":version,"diagnostics":diags}}),
            )?;
        }
    }
    Ok(())
}

fn handle(
    message: Result<Value, String>,
    out: &mut impl Write,
    docs: &mut HashMap<String, Document>,
    index: &mut ComponentIndex,
    initialized: &mut bool,
    shutdown: &mut bool,
    watch_files: &mut bool,
) -> Result<Flow, String> {
    let message = match message {
        Ok(message) => message,
        Err(error) => {
            send(
                out,
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":error}}),
            )?;
            return Ok(Flow::Continue);
        }
    };
    let method = message["method"].as_str().unwrap_or("");
    let params = &message["params"];
    // Responses to our capability registration are not requests to answer.
    if method.is_empty() {
        return Ok(Flow::Continue);
    }
    if method == "initialized" && *watch_files {
        send(
            out,
            json!({"jsonrpc":"2.0","id":"gpui-rsx/watch-config","method":"client/registerCapability","params":{"registrations":[{"id":"gpui-rsx/config","method":"workspace/didChangeWatchedFiles","registerOptions":{"watchers":[{"globPattern":"**/rsx.toml","kind":7},{"globPattern":"**/Cargo.toml","kind":7}]}}]}}),
        )?;
        *watch_files = false;
        return Ok(Flow::Continue);
    }
    if method == "exit" {
        return Ok(Flow::Exit(if *shutdown {
            Ok(())
        } else {
            Err("exit before shutdown".into())
        }));
    }
    if method == "textDocument/didOpen" || method == "textDocument/didChange" {
        let doc = &params["textDocument"];
        let uri = doc["uri"].as_str().unwrap_or("").to_owned();
        let version = doc["version"].as_i64();
        if method.ends_with("didChange")
            && let Some(previous) = docs.get(&uri)
            && version
                .zip(previous.version)
                .is_some_and(|(new, old)| new <= old)
        {
            return Ok(Flow::Continue);
        }
        let text = if method.ends_with("didOpen") {
            doc["text"].as_str().map(str::to_owned)
        } else {
            match params["contentChanges"].as_array().map(|changes| {
                apply_content_changes(docs.get(&uri).map_or("", |doc| &doc.source), changes)
            }) {
                Some(Ok(text)) => Some(text),
                Some(Err(error)) => {
                    send(
                        out,
                        json!({"jsonrpc":"2.0","method":"window/logMessage","params":{"type":2,"message":format!("Ignored invalid edit: {error}")}}),
                    )?;
                    None
                }
                None => None,
            }
        };
        if let Some(text) = text {
            let changed_defs = update_index_for_uri(index, &uri, &text);
            let external = visible_external(index, &uri, &text);
            let document = match docs.get(&uri) {
                Some(previous) if method.ends_with("didChange") => {
                    let lines = protocol::LineIndex::new(&text);
                    previous.updated_with_external(text, lines, &external)
                }
                _ => Document::new_with_external(&uri, &text, &external),
            };
            let changed_uri = uri.clone();
            publish(out, docs, uri, version, document)?;
            if changed_defs {
                refresh_dependents(out, docs, index, &changed_uri)?;
            }
        }
    } else if method == "workspace/didChangeWatchedFiles" {
        // A manifest may have toggled `tailwind-scale`; resolve features again.
        crate::config::clear_feature_cache();
        let uris: Vec<_> = docs.keys().cloned().collect();
        for uri in uris {
            if let Some(document) = docs.get(&uri) {
                let mut refreshed = Document::new(&uri, &document.source);
                refreshed.version = document.version;
                let diagnostics = diagnostics(&refreshed);
                docs.insert(uri.clone(), refreshed);
                send(
                    out,
                    json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":diagnostics}}),
                )?;
            }
        }
    } else if method == "textDocument/didClose" {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        docs.remove(uri);
        send(
            out,
            json!({"jsonrpc":"2.0","method":"textDocument/publishDiagnostics","params":{"uri":uri,"diagnostics":[]}}),
        )?;
    } else if let Some(id) = message.get("id") {
        let response = if *shutdown {
            json!({"jsonrpc":"2.0","id":id,"error":{"code":-32600,"message":"server is shutting down"}})
        } else if !*initialized && method != "initialize" {
            json!({"jsonrpc":"2.0","id":id,"error":{"code":-32002,"message":"server not initialized"}})
        } else {
            match method {
                "initialize" => {
                    *initialized = true;
                    *watch_files = params["capabilities"]["workspace"]["didChangeWatchedFiles"]["dynamicRegistration"]
                        == true;
                    if let Some(folders) = params["workspaceFolders"].as_array() {
                        for folder in folders {
                            if let Some(uri) = folder["uri"].as_str()
                                && let Some(path) = uri_path(uri)
                            {
                                index.scan_directory(&path);
                            }
                        }
                    } else if let Some(root_uri) = params["rootUri"].as_str()
                        && let Some(path) = uri_path(root_uri)
                    {
                        index.scan_directory(&path);
                    } else if let Some(root_path) = params["rootPath"].as_str() {
                        index.scan_directory(std::path::Path::new(root_path));
                    }
                }
                "shutdown" => *shutdown = true,
                _ => {}
            }
            match features::request_with_index(method, params, docs, Some(index)) {
                Ok(result) => json!({"jsonrpc":"2.0","id":id,"result":result}),
                Err(features::Unsupported) => {
                    json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":format!("unsupported method {method}")}})
                }
            }
        };
        send(out, response)?;
    }
    Ok(Flow::Continue)
}
#[cfg(test)]
mod tests {
    use super::*;
    use protocol::range;

    #[test]
    fn incremental_notifications_keep_errors_and_ignore_stale_or_bad_updates() {
        let uri = "file:///tmp/incremental-rsx.rs";
        let source = "fn f(){rsx!{<div class=\"flex-colum\"/>};}";
        let start = source.find("flex-colum").unwrap();
        let mut server = Server::new();
        server.run(json!({"method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"version":1,"text":source}}}));
        server.docs.get_mut(uri).unwrap().config_error = Some("bad theme".into());
        server.run(json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":2},"contentChanges":[{"range":range(source,start,start+10),"text":"flex-col"}]}}));
        assert!(server.docs[uri].source.contains("flex-col\""));
        assert!(server.docs[uri].analysis.diagnostics.is_empty());
        assert_eq!(server.docs[uri].config_error.as_deref(), Some("bad theme"));
        server.run(json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":1},"contentChanges":[{"text":"stale"}]}}));
        server.run(json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":3},"contentChanges":[{"range":{"start":{"line":9,"character":0},"end":{"line":9,"character":1}},"text":"bad"}]}}));
        assert!(server.docs[uri].source.contains("flex-col\""));
        assert_eq!(server.docs[uri].version, Some(2));
        assert!(server.output().contains("Ignored invalid edit"));
    }

    /// The mutable server state `handle` threads between messages.
    struct Server {
        out: Vec<u8>,
        docs: HashMap<String, Document>,
        index: ComponentIndex,
        initialized: bool,
        shutdown: bool,
        watch_files: bool,
    }

    impl Server {
        fn new() -> Self {
            Self {
                out: Vec::new(),
                docs: HashMap::new(),
                index: ComponentIndex::new(),
                initialized: false,
                shutdown: false,
                watch_files: false,
            }
        }

        fn run(&mut self, message: Value) -> Flow {
            self.handle(Ok(message))
        }

        fn handle(&mut self, message: Result<Value, String>) -> Flow {
            handle(
                message,
                &mut self.out,
                &mut self.docs,
                &mut self.index,
                &mut self.initialized,
                &mut self.shutdown,
                &mut self.watch_files,
            )
            .unwrap()
        }

        fn output(&self) -> String {
            String::from_utf8_lossy(&self.out).into_owned()
        }
    }

    #[test]
    fn registers_config_watchers_only_when_supported_and_ignores_the_response() {
        let mut server = Server::new();
        server.run(json!({"id":1,"method":"initialize","params":{"capabilities":{"workspace":{"didChangeWatchedFiles":{"dynamicRegistration":true}}}}}));
        server.run(json!({"method":"initialized","params":{}}));
        assert!(server.output().contains("client/registerCapability"));
        assert!(server.output().contains("**/rsx.toml"));
        assert!(server.output().contains("**/Cargo.toml"));
        let len = server.out.len();
        server.run(json!({"id":"gpui-rsx/watch-config","result":null}));
        server.run(json!({"method":"initialized","params":{}}));
        assert_eq!(server.out.len(), len);
    }

    #[test]
    fn cross_file_component_index_supports_diagnostics_hover_definition_and_live_refresh() {
        let dir = tempfile::tempdir().unwrap();
        let comp_path = dir.path().join("components/user_card.rs");
        let view_path = dir.path().join("view.rs");
        std::fs::create_dir_all(comp_path.parent().unwrap()).unwrap();
        let card_v1 = r#"
            /// Displays a user profile.
            #[component]
            pub struct UserCard {
                name: String,
                avatar: String,
            }
        "#;
        let view_src = r#"
            use crate::components::user_card::UserCard as ProfileCard;
            fn render() { rsx! { <ProfileCard name={"Ada"} /> }; }
        "#;
        std::fs::write(&comp_path, card_v1).unwrap();
        std::fs::write(&view_path, view_src).unwrap();
        let comp_uri = protocol::path_uri(&comp_path);
        let view_uri = protocol::path_uri(&view_path);

        let mut server = Server::new();
        server.run(json!({
            "id": 1,
            "method": "initialize",
            "params": { "rootUri": protocol::path_uri(dir.path()) }
        }));
        server.run(json!({
            "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": view_uri, "version": 1, "text": view_src } }
        }));
        // Missing required `avatar` prop should be diagnosed.
        assert!(
            server.docs[&view_uri]
                .analysis
                .diagnostics
                .iter()
                .any(|d| d.code.as_deref() == Some("rsx/missing-component-prop")
                    && d.message.contains("avatar"))
        );

        // Go to definition on `<ProfileCard` jumps to `user_card.rs`.
        let tag_offset = view_src.find("<ProfileCard").unwrap() + 2;
        let def = features::request_with_index(
            "textDocument/definition",
            &json!({
                "textDocument": { "uri": view_uri },
                "position": server.docs[&view_uri].position(tag_offset)
            }),
            &server.docs,
            Some(&server.index),
        )
        .unwrap();
        assert_eq!(def["uri"], comp_uri);

        // Making `avatar` optional in `user_card.rs` clears the diagnostic in `view.rs`.
        let card_v2 = card_v1.replace("avatar: String,", "#[prop(default)] avatar: String,");
        server.run(json!({
            "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": comp_uri, "version": 1, "text": card_v2 } }
        }));
        assert!(
            server.docs[&view_uri]
                .analysis
                .diagnostics
                .iter()
                .all(|d| d.code.as_deref() != Some("rsx/missing-component-prop"))
        );

        // Semantic tokens delta returns minimal edits when previousResultId matches.
        let full = features::request_with_index(
            "textDocument/semanticTokens/full",
            &json!({ "textDocument": { "uri": view_uri } }),
            &server.docs,
            Some(&server.index),
        )
        .unwrap();
        let result_id = full["resultId"].as_str().unwrap().to_owned();
        let delta = features::request_with_index(
            "textDocument/semanticTokens/full/delta",
            &json!({ "textDocument": { "uri": view_uri }, "previousResultId": result_id }),
            &server.docs,
            Some(&server.index),
        )
        .unwrap();
        assert_eq!(delta["edits"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn lsp_refactor_references_rename_auto_import_and_didchange_delta_end_to_end() {
        let dir = tempfile::tempdir().unwrap();
        let toml_path = dir.path().join("rsx.toml");
        let comp_path = dir.path().join("src/components/badge.rs");
        let view_path = dir.path().join("src/view.rs");
        let unimported_path = dir.path().join("src/other.rs");
        std::fs::create_dir_all(comp_path.parent().unwrap()).unwrap();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[package]\nname = \"lsp-v017\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        )
        .unwrap();
        std::fs::write(&toml_path, "[colors]\nbrand = \"#123456\"\n").unwrap();
        let badge_src = "#[component]\npub struct Badge { pub badge_text: String }\n";
        let view_src = concat!(
            "use crate::components::badge::Badge;\n",
            "fn view() { rsx! { <Badge badgeText={\"hi\"} class=\"bg-brand flex\" /> }; }\n",
        );
        let other_src =
            "use gpui_rsx::rsx;\nfn other() { rsx! { <Badge badgeText={\"x\"} /> }; }\n";
        std::fs::write(&comp_path, badge_src).unwrap();
        std::fs::write(&view_path, view_src).unwrap();
        std::fs::write(&unimported_path, other_src).unwrap();
        std::fs::write(dir.path().join("src/lib.rs"), "pub mod components;\n").unwrap();

        let toml_uri = protocol::path_uri(&std::fs::canonicalize(&toml_path).unwrap_or(toml_path));
        let comp_uri = protocol::path_uri(&comp_path);
        let view_uri = protocol::path_uri(&view_path);
        let other_uri = protocol::path_uri(&unimported_path);

        let mut server = Server::new();
        server.run(json!({
            "id": 1,
            "method": "initialize",
            "params": { "rootUri": protocol::path_uri(dir.path()) }
        }));
        server.run(json!({
            "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": view_uri, "version": 1, "text": view_src } }
        }));
        server.run(json!({
            "method": "textDocument/didOpen",
            "params": { "textDocument": { "uri": other_uri, "version": 1, "text": other_src } }
        }));

        // 1. textDocument/references on `<Badge` finds definition, import, and usage.
        let tag_pos = server.docs[&view_uri].position(view_src.find("<Badge").unwrap() + 2);
        let refs = features::request_with_index(
            "textDocument/references",
            &json!({ "textDocument": { "uri": view_uri }, "position": tag_pos }),
            &server.docs,
            Some(&server.index),
        )
        .unwrap();
        assert!(refs.as_array().unwrap().len() >= 3, "{refs}");

        // 2. textDocument/rename on `<Badge` produces edits across both files.
        let rename_comp = features::request_with_index(
            "textDocument/rename",
            &json!({
                "textDocument": { "uri": view_uri },
                "position": tag_pos,
                "newName": "Pill"
            }),
            &server.docs,
            Some(&server.index),
        )
        .unwrap();
        assert!(
            rename_comp["changes"][&comp_uri].is_array(),
            "{rename_comp}"
        );
        assert!(
            rename_comp["changes"][&view_uri].is_array(),
            "{rename_comp}"
        );

        // 3. textDocument/rename on prop `badgeText` updates definition and camelCase usage.
        let prop_pos = server.docs[&view_uri].position(view_src.find("badgeText").unwrap() + 2);
        let rename_prop = features::request_with_index(
            "textDocument/rename",
            &json!({
                "textDocument": { "uri": view_uri },
                "position": prop_pos,
                "newName": "label_text"
            }),
            &server.docs,
            Some(&server.index),
        )
        .unwrap();
        assert_eq!(
            rename_prop["changes"][&comp_uri][0]["newText"],
            "label_text"
        );
        assert_eq!(rename_prop["changes"][&view_uri][0]["newText"], "labelText");

        // 4. textDocument/rename on theme class `bg-brand` updates rsx.toml and view.rs.
        let class_pos = server.docs[&view_uri].position(view_src.find("bg-brand").unwrap() + 4);
        let rename_tok = features::request_with_index(
            "textDocument/rename",
            &json!({
                "textDocument": { "uri": view_uri },
                "position": class_pos,
                "newName": "accent"
            }),
            &server.docs,
            Some(&server.index),
        )
        .unwrap();
        assert_eq!(
            rename_tok["changes"][&toml_uri][0]["newText"], "accent",
            "rename_tok={rename_tok}, toml_uri={toml_uri}"
        );
        assert_eq!(rename_tok["changes"][&view_uri][0]["newText"], "bg-accent");

        // 5. textDocument/codeAction on unimported `<Badge` offers auto-import.
        let other_tag = other_src.find("<Badge").unwrap() + 2;
        let actions = features::request_with_index(
            "textDocument/codeAction",
            &json!({
                "textDocument": { "uri": other_uri },
                "range": server.docs[&other_uri].range(other_tag, other_tag + 1)
            }),
            &server.docs,
            Some(&server.index),
        )
        .unwrap();
        assert!(
            actions.as_array().unwrap().iter().any(|a| a["title"]
                .as_str()
                .unwrap_or("")
                .contains("Import `crate::components::badge::Badge`")),
            "{actions}"
        );

        // 6. End-to-end didChange preserves semanticTokens delta cache through `handle`.
        let full = features::request_with_index(
            "textDocument/semanticTokens/full",
            &json!({ "textDocument": { "uri": view_uri } }),
            &server.docs,
            Some(&server.index),
        )
        .unwrap();
        let rid = full["resultId"].as_str().unwrap().to_owned();
        let flex_start = view_src.find(" flex").unwrap();
        server.run(json!({
            "method": "textDocument/didChange",
            "params": {
                "textDocument": { "uri": view_uri, "version": 2 },
                "contentChanges": [{
                    "range": server.docs[&view_uri].range(flex_start, flex_start + 5),
                    "text": ""
                }]
            }
        }));
        let delta = features::request_with_index(
            "textDocument/semanticTokens/full/delta",
            &json!({ "textDocument": { "uri": view_uri }, "previousResultId": rid }),
            &server.docs,
            Some(&server.index),
        )
        .unwrap();
        assert!(
            delta["edits"].is_array(),
            "expected delta edits, got {delta}"
        );
        assert!(!delta["edits"].as_array().unwrap().is_empty());
    }

    #[test]
    fn handle_tracks_lifecycle_and_reports_framing_errors() {
        let mut server = Server::new();

        // A request before `initialize` is rejected with the spec's code.
        assert!(matches!(
            server.run(json!({"id":1,"method":"textDocument/hover","params":{}})),
            Flow::Continue
        ));
        assert!(server.output().contains("-32002"));

        server.run(json!({"id":2,"method":"initialize","params":{}}));
        assert!(server.initialized);

        // Opening a document publishes diagnostics and stores it.
        let uri = "file:///tmp/handle-test.rs";
        server.run(
            json!({"method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"version":1,"text":"fn f(){rsx!{<div class=\"flex-colum\"/>};}"}}}),
        );
        assert!(server.docs.contains_key(uri));
        assert!(server.output().contains("flex-colum"));

        // didChange keeps the resolved mode and uses the last content change.
        let before = server.docs[uri].mode.scale();
        server.run(
            json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":2},"contentChanges":[{"text":"ignored"},{"text":"fn f(){rsx!{<div class=\"flex\"/>};}"}]}}),
        );
        assert!(server.docs[uri].source.contains("class=\"flex\""));
        assert_eq!(server.docs[uri].mode.scale(), before);

        // didClose clears diagnostics and forgets the document.
        server.run(json!({"method":"textDocument/didClose","params":{"textDocument":{"uri":uri}}}));
        assert!(!server.docs.contains_key(uri));

        // A malformed body is answered with -32700 instead of stopping the loop.
        server.handle(Err("bad json".into()));
        assert!(server.output().contains("-32700"));

        // `shutdown` is answered, then any further request is refused.
        server.run(json!({"id":3,"method":"shutdown","params":{}}));
        assert!(server.shutdown);
        server.run(json!({"id":4,"method":"textDocument/hover","params":{}}));
        assert!(server.output().contains("-32600"));

        // `exit` after `shutdown` succeeds; before it, it is an error.
        assert!(matches!(
            server.run(json!({"method":"exit"})),
            Flow::Exit(Ok(()))
        ));
        let mut fresh = Server::new();
        assert!(matches!(
            fresh.run(json!({"method":"exit"})),
            Flow::Exit(Err(_))
        ));
    }

    #[test]
    fn handle_refreshes_watched_files_and_ignores_unknown_notifications() {
        let mut server = Server::new();
        server.run(json!({"id":1,"method":"initialize","params":{}}));
        let uri = "file:///tmp/watched.rs";
        server.run(
            json!({"method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"version":1,"text":"fn f(){rsx!{<div class=\"flex-colum\"/>};}"}}}),
        );
        let before = server.output().len();

        // Re-resolving watched files republishes diagnostics for every open document.
        server.run(json!({"method":"workspace/didChangeWatchedFiles","params":{"changes":[]}}));
        let published = &server.output()[before..];
        assert!(
            published.contains("textDocument/publishDiagnostics"),
            "{published}"
        );
        assert!(published.contains("flex-colum"), "{published}");
        assert!(server.docs.contains_key(uri));

        // Unknown notifications (no id) are silently dropped.
        let before = server.output().len();
        server.run(json!({"method":"$/cancelRequest","params":{"id":1}}));
        assert_eq!(server.output().len(), before);
    }

    #[test]
    fn handle_maps_request_failures_to_jsonrpc_codes() {
        let mut server = Server::new();
        server.run(json!({"id":1,"method":"initialize","params":{}}));
        let uri = "file:///tmp/codes.rs";
        // Not a token stream, so formatting cannot run; that is a null result, not an error.
        server.run(
            json!({"method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"version":1,"text":"fn f( {"}}}),
        );
        server.run(json!({"id":2,"method":"textDocument/formatting","params":{"textDocument":{"uri":uri}}}));
        let response = server.output();
        assert!(response.contains(r#""result":null"#), "{response}");
        assert!(!response.contains("-32603"), "{response}");

        server.run(
            json!({"id":3,"method":"textDocument/foldingRange","params":{"textDocument":{"uri":uri}}}),
        );
        assert!(server.output().contains("-32601"), "{}", server.output());
    }

    #[test]
    fn did_change_without_an_open_document_still_loads_it() {
        let mut server = Server::new();
        server.run(json!({"id":1,"method":"initialize","params":{}}));
        let uri = "file:///tmp/unopened.rs";

        // An editor may send changes for a file it never announced; the server must cope.
        server.run(
            json!({"method":"textDocument/didChange","params":{"textDocument":{"uri":uri,"version":3},"contentChanges":[{"text":"fn f(){rsx!{<div class=\"flex-colum\"/>};}"}]}}),
        );
        assert!(server.docs.contains_key(uri));
        assert!(server.output().contains("flex-colum"));

        // didOpen without a `text` field is ignored rather than clearing the document.
        server.run(json!({"method":"textDocument/didOpen","params":{"textDocument":{"uri":uri,"version":4}}}));
        assert!(server.docs[uri].source.contains("flex-colum"));
    }
}
