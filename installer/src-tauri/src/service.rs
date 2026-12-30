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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ServiceState {
    pub running: bool,
    /// Whether the Engine starts when the person signs in.
    pub login_start: bool,
}

fn parse_state(document: &Value) -> Option<ServiceState> {
    Some(ServiceState {
        running: document.get("running")?.as_bool()?,
        login_start: document.get("login_start")?.as_bool()?,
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
fn last_object(output: &str) -> Option<Value> {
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

/// Runs `ian service <arguments> --json` and returns the state that it reports.
fn run(setup: &Setup, arguments: &[&str], note: &dyn Fn(&str)) -> Result<ServiceState, Problem> {
    let ian = places::installed_ian(&setup.runtime, setup.system)
        .ok_or_else(|| Problem::new(problem::SERVICE_FAILED, "no Engine is installed"))?;
    let mut command = Command::new(&ian);
    command
        .arg("service")
        .args(arguments)
        .arg("--json")
        .env_clear()
        .envs(&setup.environment);
    note(&format!(
        "run {} service {} --json",
        ian.display(),
        arguments.join(" ")
    ));
    let output = output_within(&mut command, "", COMMAND_TIME).map_err(|error| {
        Problem::new(
            problem::SERVICE_FAILED,
            format!("{}: {error}", ian.display()),
        )
    })?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    for line in stdout.lines() {
        note(line);
    }
    for line in stderr.lines() {
        note(&format!("stderr: {line}"));
    }
    let document = last_object(&stdout);
    if !output.status.success() {
        let reason = if document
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
    document.as_ref().and_then(parse_state).ok_or_else(|| {
        Problem::new(
            problem::SERVICE_FAILED,
            format!("the answer was not understood: {}", stdout.trim()),
        )
    })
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
        let output = "a warning {not json}\n{\n  \"running\": true,\n  \"service\": {\n    \"port\": 1\n  },\n  \"login_start\": false\n}\n";
        assert_eq!(
            last_object(output).as_ref().and_then(parse_state),
            Some(ServiceState {
                running: true,
                login_start: false
            })
        );
        assert_eq!(last_object("no document"), None);
        assert_eq!(parse_state(&json!({"running": true})), None);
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
