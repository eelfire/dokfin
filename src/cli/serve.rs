use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};
use clap::{Args, CommandFactory, Parser};
use serde::Deserialize;
use std::sync::{Arc, Mutex};

use crate::cli::{dispatch, Cli};
use crate::core::errors::DokfinError;
use crate::core::output::OutputFormat;

#[derive(Args)]
pub struct ServeArgs {
    #[arg(long, default_value_t = 5000)]
    pub port: u16,

    /// Directory of built frontend static files, served at "/" (SPA fallback).
    #[arg(long)]
    pub static_dir: Option<String>,
}

struct AppState {
    conn: Mutex<rusqlite::Connection>,
    static_dir: Option<String>,
}

#[derive(Deserialize)]
struct ExecRequest {
    args: Vec<String>,
}

// ponytail: one generic endpoint reusing clap's own parser/validator instead of
// hand-writing a route per CLI subcommand — same surface, same invariants, no duplication.
async fn exec_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ExecRequest>,
) -> (StatusCode, Vec<u8>) {
    let mut argv = vec!["dokfin".to_string()];
    argv.extend(req.args);
    argv.push("--format".to_string());
    argv.push("json".to_string());
    run_argv(&state, argv)
}

fn run_argv(state: &AppState, argv: Vec<String>) -> (StatusCode, Vec<u8>) {
    let cli = match Cli::try_parse_from(&argv) {
        Ok(c) => c,
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                format!("{{\"error\":{}}}", serde_json::to_string(&e.to_string()).unwrap()).into_bytes(),
            )
        }
    };

    let conn = state.conn.lock().unwrap();
    let mut out = Vec::new();
    match dispatch(cli.command, &OutputFormat::Json, &conn, &mut out) {
        Ok(()) => (StatusCode::OK, out),
        Err(e) => {
            let code = e.downcast_ref::<DokfinError>().map(|d| d.exit_code()).unwrap_or(3);
            let status = match code {
                1 => StatusCode::BAD_REQUEST,
                2 => StatusCode::CONFLICT,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            };
            let body = format!("{{\"error\":{}}}", serde_json::to_string(&e.to_string()).unwrap());
            (status, body.into_bytes())
        }
    }
}

// Saves the uploaded file to a temp path, appends that path as the trailing positional
// arg (matches `sync epfo <file>` / `sync zerodha --book <id> <file>`), runs it, cleans up.
async fn upload_handler(State(state): State<Arc<AppState>>, mut multipart: Multipart) -> (StatusCode, Vec<u8>) {
    let mut args: Vec<String> = Vec::new();
    let mut file_path: Option<std::path::PathBuf> = None;

    loop {
        let field = match multipart.next_field().await {
            Ok(Some(f)) => f,
            Ok(None) => break,
            Err(e) => return (StatusCode::BAD_REQUEST, format!("{{\"error\":\"{e}\"}}").into_bytes()),
        };
        match field.name().unwrap_or("") {
            "args" => {
                let text = field.text().await.unwrap_or_default();
                args = serde_json::from_str(&text).unwrap_or_default();
            }
            "file" => {
                let bytes = match field.bytes().await {
                    Ok(b) => b,
                    Err(e) => return (StatusCode::BAD_REQUEST, format!("{{\"error\":\"{e}\"}}").into_bytes()),
                };
                let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
                let path = std::env::temp_dir().join(format!("dokfin-upload-{nanos:x}.csv"));
                if std::fs::write(&path, &bytes).is_err() {
                    return (StatusCode::INTERNAL_SERVER_ERROR, b"{\"error\":\"failed to save upload\"}".to_vec());
                }
                file_path = Some(path);
            }
            _ => {}
        }
    }

    let Some(path) = file_path else {
        return (StatusCode::BAD_REQUEST, b"{\"error\":\"missing file\"}".to_vec());
    };

    let mut argv = vec!["dokfin".to_string()];
    argv.extend(args);
    argv.push(path.to_string_lossy().to_string());
    argv.push("--format".to_string());
    argv.push("json".to_string());

    let result = run_argv(&state, argv);
    let _ = std::fs::remove_file(&path);
    result
}

async fn schema_handler() -> Json<serde_json::Value> {
    Json(walk_command(&Cli::command()))
}

fn walk_command(cmd: &clap::Command) -> serde_json::Value {
    let args: Vec<serde_json::Value> = cmd
        .get_arguments()
        .filter(|a| a.get_id() != "help" && a.get_id() != "format" && a.get_id() != "db_path")
        .map(|a| {
            serde_json::json!({
                "name": a.get_id().as_str(),
                "long": a.get_long(),
                "required": a.is_required_set(),
                "help": a.get_help().map(|h| h.to_string()),
                "possible_values": a.get_possible_values().iter().map(|p| p.get_name().to_string()).collect::<Vec<_>>(),
            })
        })
        .collect();

    serde_json::json!({
        "name": cmd.get_name(),
        "about": cmd.get_about().map(|s| s.to_string()),
        "args": args,
        "subcommands": cmd.get_subcommands().map(walk_command).collect::<Vec<_>>(),
    })
}

pub fn run(args: ServeArgs, conn: rusqlite::Connection) -> anyhow::Result<()> {
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(serve(args, conn))
}

async fn serve(args: ServeArgs, conn: rusqlite::Connection) -> anyhow::Result<()> {
    let static_dir = args.static_dir.clone();
    let state = Arc::new(AppState { conn: Mutex::new(conn), static_dir: static_dir.clone() });

    let mut router = Router::new()
        .route("/api/exec", post(exec_handler))
        .route("/api/upload", post(upload_handler))
        .route("/api/schema", get(schema_handler));

    if let Some(dir) = &state.static_dir {
        router = router.fallback_service(tower_http::services::ServeDir::new(dir));
    }

    let router = router.with_state(state);
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", args.port)).await?;
    eprintln!("dokfin serve listening on http://127.0.0.1:{}", args.port);
    axum::serve(listener, router).await?;
    Ok(())
}
