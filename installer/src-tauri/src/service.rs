//! The Engine's background service: whether it runs, and starting and stopping it.
//!
//! Every step is one of the Engine's own `ian service` commands with `--json`. The suite installer never reads the
//! Engine's credential and never calls its API.

use std::process::Command;
use std::time::Duration;

use serde::Serialize;
use serde_json::Value;

use crate::actions::{Setup, output_within};
use crate::places;
use crate::problem::{self, Problem};

/// How long one command may run. The Engine itself waits 30 seconds for its service to start or stop.
const COMMAND_TIME: Duration = Duration::from_secs(90);
/// The code with which `ian service stop --when-idle` says that a refresh runs or waits.
const BUSY_CODE: &str = "operation_in_progress";

/// What `ian service status --json` says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServiceState {
    pub running: bool,
    /// Whether the Engine starts when the person signs in.
    pub login_start: bool,
    /// The API versions that the running service serves; empty when it does not run.
    pub api_versions: Vec<String>,
    /// What the running service reports; `None` when it does not run or did not answer.
    pub engine: Option<EngineFacts>,
}

/// The facts of a running service that the screen shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct EngineFacts {
    pub started_at: Option<String>,
    pub refresh_running: bool,
    pub refreshes_waiting: usize,
    pub next_scheduled_run: Option<String>,
    pub latest_error: Option<LatestError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LatestError {
    pub reason_code: String,
    pub occurred_at: String,
    pub request_id: String,
}

fn text(document: &Value, name: &str) -> Option<String> {
    document.get(name)?.as_str().map(str::to_string)
}

fn parse_facts(engine: &Value) -> Option<EngineFacts> {
    if !engine.is_object() {
        return None;
    }
    Some(EngineFacts {
        started_at: text(engine, "started_at"),
        refresh_running: engine
            .get("running_refresh_id")
            .is_some_and(|id| !id.is_null()),
        refreshes_waiting: engine
            .get("queued_refresh_ids")
            .and_then(Value::as_array)
            .map_or(0, Vec::len),
        next_scheduled_run: text(engine, "next_scheduled_run"),
        latest_error: engine.get("latest_error").and_then(|error| {
            Some(LatestError {
                reason_code: text(error, "reason_code")?,
                occurred_at: text(error, "occurred_at")?,
                request_id: text(error, "request_id")?,
            })
        }),
    })
}

fn parse_state(document: &Value) -> Option<ServiceState> {
    Some(ServiceState {
        running: document.get("running")?.as_bool()?,
        login_start: document.get("login_start")?.as_bool()?,
        api_versions: document
            .pointer("/service/api_versions")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|version| version.as_str().map(str::to_string))
            .collect(),
        engine: document.get("engine").and_then(parse_facts),
    })
}

/// True when a failure document names `code` as its reason.
fn names_reason(document: &Value, code: &str) -> bool {
    match document {
        Value::Object(fields) => fields.iter().any(|(name, value)| {
            (name == "reason_code" && value.as_str() == Some(code)) || names_reason(value, code)
        }),
        Value::Array(items) => items.iter().any(|item| names_reason(item, code)),
        _ => false,
    }
}

/// The last JSON object in a command's output. The Engine writes it over several lines.
pub fn last_object(output: &str) -> Option<Value> {
    output
        .match_indices('{')
        .filter(|(at, _)| *at == 0 || output[..*at].ends_with('\n'))
        .find_map(|(at, _)| {
            serde_json::Deserializer::from_str(&output[at..])
                .into_iter::<Value>()
                .next()?
                .ok()
        })
}

/// What the log may keep of one command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    /// The command and everything it printed.
    All,
    /// Only that a command ran: its arguments or its answer hold personal data.
    Nothing,
}

/// What one `ian` command printed, and whether it ended with success.
pub struct Printed {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Runs one `ian` command and returns what it printed, also when it ended without success.
pub fn ian_run(
    setup: &Setup,
    arguments: &[&str],
    limit: Duration,
    keep: Keep,
    note: &dyn Fn(&str),
) -> Result<Printed, Problem> {
    let ian = places::installed_ian(&setup.runtime, setup.system)
        .ok_or_else(|| Problem::new(problem::SERVICE_FAILED, "no Engine is installed"))?;
    let mut command = Command::new(&ian);
    command.args(arguments).env_clear().envs(&setup.environment);
    if keep == Keep::All {
        note(&format!("run {} {}", ian.display(), arguments.join(" ")));
    }
    let output = output_within(&mut command, "", limit).map_err(|error| {
        Problem::new(
            problem::SERVICE_FAILED,
            format!("{}: {error}", ian.display()),
        )
    })?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    if keep == Keep::All {
        for line in stdout.lines() {
            note(line);
        }
        for line in stderr.lines() {
            note(&format!("stderr: {line}"));
        }
    }
    Ok(Printed {
        success: output.status.success(),
        stdout,
        stderr,
    })
}

/// Runs one `ian` command and returns what it printed. A command that fails gives [`problem::BUSY`] when a refresh
/// runs or waits, else [`problem::SERVICE_FAILED`] with what the Engine said.
pub fn ian_output(
    setup: &Setup,
    arguments: &[&str],
    keep: Keep,
    note: &dyn Fn(&str),
) -> Result<String, Problem> {
    let Printed {
        success,
        stdout,
        stderr,
    } = ian_run(setup, arguments, COMMAND_TIME, keep, note)?;
    if !success {
        let reason = if last_object(&stdout)
            .as_ref()
            .is_some_and(|document| names_reason(document, BUSY_CODE))
        {
            problem::BUSY
        } else {
            problem::SERVICE_FAILED
        };
        return Err(Problem::new(
            reason,
            format!("{}{}", stdout.trim(), stderr.trim()),
        ));
    }
    Ok(stdout)
}

/// Runs one `ian` command with `--json` and returns its document.
pub fn ian_document(
    setup: &Setup,
    arguments: &[&str],
    keep: Keep,
    note: &dyn Fn(&str),
) -> Result<Value, Problem> {
    let mut all = arguments.to_vec();
    all.push("--json");
    let stdout = ian_output(setup, &all, keep, note)?;
    last_object(&stdout)
        .ok_or_else(|| not_understood(if keep == Keep::All { stdout.trim() } else { "" }))
}

pub fn not_understood(answer: &str) -> Problem {
    Problem::new(
        problem::SERVICE_FAILED,
        format!("the answer was not understood: {answer}"),
    )
}

/// Runs `ian service <arguments> --json` and returns the state that it reports.
fn run(setup: &Setup, arguments: &[&str], note: &dyn Fn(&str)) -> Result<ServiceState, Problem> {
    let mut all = vec!["service"];
    all.extend_from_slice(arguments);
    let document = ian_document(setup, &all, Keep::All, note)?;
    parse_state(&document).ok_or_else(|| not_understood(&document.to_string()))
}

/// The state of the service, or `None` when no Engine is installed.
pub fn read_state(setup: &Setup) -> Result<Option<ServiceState>, Problem> {
    if places::installed_engine(&setup.runtime).is_none() {
        return Ok(None);
    }
    run(setup, &["status"], &|_| {}).map(Some)
}

pub fn start_service(setup: &Setup, note: &dyn Fn(&str)) -> Result<(), Problem> {
    let state = run(setup, &["start"], note)?;
    if state.running {
        Ok(())
    } else {
        Err(Problem::new(
            problem::SERVICE_FAILED,
            "the Engine did not start",
        ))
    }
}

/// Stops the service. Without `force` a running or waiting refresh stops nothing and gives [`problem::BUSY`].
pub fn stop_service(setup: &Setup, force: bool, note: &dyn Fn(&str)) -> Result<(), Problem> {
    let arguments: &[&str] = if force {
        &["stop"]
    } else {
        &["stop", "--when-idle"]
    };
    run(setup, arguments, note).map(|_| ())
}

pub fn set_login_start(setup: &Setup, enabled: bool, note: &dyn Fn(&str)) -> Result<(), Problem> {
    let command = if enabled { "enable" } else { "disable" };
    run(setup, &[command], note).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_state_is_read_from_a_document_on_several_lines() {
        let output = "a warning {not json}\n{\n  \"running\": true,\n  \"service\": {\n    \"port\": 1,\n    \"api_versions\": [\"v1\"]\n  },\n  \"login_start\": false\n}\n";
        assert_eq!(
            last_object(output).as_ref().and_then(parse_state),
            Some(ServiceState {
                running: true,
                login_start: false,
                api_versions: vec!["v1".to_string()],
                engine: None
            })
        );
        assert_eq!(last_object("no document"), None);
        assert_eq!(parse_state(&json!({"running": true})), None);
    }

    #[test]
    fn the_facts_of_a_running_service_are_read() {
        let document = json!({"running": true, "login_start": true, "engine": {
            "started_at": "2027-01-01T00:00:00+00:00",
            "running_refresh_id": "a",
            "queued_refresh_ids": ["b", "c"],
            "next_scheduled_run": null,
            "latest_error": {"reason_code": "execution_error", "occurred_at": "t", "request_id": "r"}
        }});
        let facts = parse_state(&document)
            .and_then(|state| state.engine)
            .unwrap();
        assert!(facts.refresh_running);
        assert_eq!(facts.refreshes_waiting, 2);
        assert_eq!(facts.next_scheduled_run, None);
        assert_eq!(facts.latest_error.unwrap().request_id, "r");
    }

    #[test]
    fn a_refresh_that_stops_the_stop_is_recognized() {
        assert!(names_reason(
            &json!({"failure": {"reason_code": "operation_in_progress"}}),
            BUSY_CODE
        ));
        assert!(!names_reason(
            &json!({"reason_code": "execution_error"}),
            BUSY_CODE
        ));
    }
}
