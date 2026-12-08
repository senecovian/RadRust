use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use radrust_core::{Error, Project, Proposal, Result, Store, revision, win32};
use schemars::schema_for;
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

fn load_proposal(path: PathBuf) -> Result<Proposal> {
    if path.as_os_str() == "-" {
        Proposal::from_reader(io::stdin().lock())
    } else {
        Proposal::load(&path)
    }
}
