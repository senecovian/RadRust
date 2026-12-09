use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use radrust_core::{ControlKind, Error, Project, Proposal, Result, Store, revision, win32};
use schemars::schema_for;
use serde::Deserialize;
use serde_json::{Value, json};

const CLI_VERSION: u32 = 1;

#[derive(Parser)]
#[command(
    version,
    about = "Inspect, review, and edit RadRust forms without the designer"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create a Cargo project with a starter RadRust form.
    Scaffold {
        directory: PathBuf,
        #[arg(long)]
        name: String,
    },
    /// Create a project document with an empty main form.
    Init {
        project: PathBuf,
        #[arg(long)]
        name: String,
    },
    /// Read the validated project and its revision.
    Inspect { project: PathBuf },
    /// Show the versioned project and proposal schemas.
    Schema,
    /// Validate a project and optionally review a proposal from one JSON request on stdin.
    Evaluate,
    /// Preview a proposal without writing changes. Use - to read the proposal from stdin.
    Review {
        project: PathBuf,
        #[arg(long)]
        proposal: PathBuf,
    },
    /// Apply a reviewed proposal if its base revision still matches. Use - for stdin.
    Apply {
        project: PathBuf,
        #[arg(long)]
        proposal: PathBuf,
    },
    /// Generate a Win32 resource script for a form.
    ExportWin32 {
        project: PathBuf,
        #[arg(long, default_value = "main")]
        form: String,
    },
}

fn main() -> ExitCode {
    match execute(Cli::parse().command) {
        Ok(result) => {
            let mut stdout = io::stdout().lock();
            if writeln!(
                stdout,
                "{}",
                json!({"version": CLI_VERSION, "result": result})
            )
            .is_ok()
            {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            let code = if matches!(error, Error::Conflict { .. }) {
                3
            } else {
                1
            };
            let _ = writeln!(
                io::stderr().lock(),
                "{}",
                json!({"version": CLI_VERSION, "error": {"code": error.code(), "message": error.to_string()}})
            );
            ExitCode::from(code)
        }
    }
}

fn execute(command: Command) -> Result<Value> {
    match command {
        Command::Scaffold { directory, name } => {
            scaffold::create(&directory, name)?;
            Ok(json!({"form": directory.join(scaffold::FORM_FILE)}))
        }
        Command::Init { project, name } => {
            let project_data = Project::new(name);
            Store::new(project).initialize(&project_data)?;
            Ok(json!({"revision": revision(&project_data), "project": project_data}))
        }
        Command::Inspect { project } => {
            let project = Store::new(project).read()?;
            Ok(json!({"revision": revision(&project), "project": project}))
        }
        Command::Schema => {
            Ok(json!({"project": schema_for!(Project), "proposal": schema_for!(Proposal)}))
        }
        Command::Evaluate => {
            let request: Evaluation = radrust_core::read_input(io::stdin().lock())?;
            let project: Project = radrust_core::read_input(request.project_source.as_bytes())?;
            project.validate()?;
            if let Some(source) = request.proposal_source {
                let proposal = Proposal::from_reader(source.as_bytes())?;
                Ok(serde_json::to_value(radrust_core::review(
                    &project, &proposal,
                )?)?)
            } else {
                let events: Vec<_> = ControlKind::ALL
                    .into_iter()
                    .filter_map(|kind| kind.event().map(|event| (kind, event)))
                    .map(|(kind, event)| json!({"kind": kind, "event": event}))
                    .collect();
                Ok(
                    json!({"revision": revision(&project), "project": project, "control_events": events}),
                )
            }
        }
        Command::Review { project, proposal } => {
            let change = Store::new(project).review(&load_proposal(proposal)?)?;
            Ok(serde_json::to_value(change)?)
        }
        Command::Apply { project, proposal } => {
            let change = Store::new(project).apply(&load_proposal(proposal)?)?;
            Ok(serde_json::to_value(change)?)
        }
        Command::ExportWin32 { project, form } => {
            let project = Store::new(project).read()?;
            let resource = win32::resource(project.form(&form)?)?;
            Ok(json!({"form_id": form, "resource": resource}))
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Evaluation {
    project_source: String,
    proposal_source: Option<String>,
}

fn load_proposal(path: PathBuf) -> Result<Proposal> {
    if path.as_os_str() == "-" {
        Proposal::from_reader(io::stdin().lock())
    } else {
        Proposal::load(&path)
    }
}
mod scaffold;
