//! The care of the installed Engine's data and settings: the SEC identity, the backups, the connected applications
//! and the diagnostic report.
//!
//! Every step is one of the Engine's own `ian` commands. The Suite Manager never opens the Engine's database or files
//! and never calls its API. The SEC identity is personal data, so no log holds the commands or answers that carry it.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::Setup;
use crate::problem::{self, Problem};
use crate::service::{self, Keep};

/// The permissions a client can hold, as the Engine names them.
const SCOPES: [&str; 5] = ["read", "analyze", "edit", "admin", "engine_admin"];

/// What the screen asks for.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Request {
    Identity,
    SaveIdentity {
        name: String,
        email: String,
    },
    Backups,
    MakeBackup,
    RestoreBackup {
        id: String,
    },
    DeleteBackup {
        id: String,
    },
    Erase {
        delete_backups: bool,
    },
    Clients,
    SetScopes {
        client_id: String,
        scopes: Vec<String>,
    },
    RemoveClient {
        client_id: String,
    },
    Diagnostics,
}

impl Request {
    /// True when the request changes something, so no other action may run beside it.
    pub fn changes(&self) -> bool {
        !matches!(self, Self::Identity | Self::Backups | Self::Clients)
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Identity => "identity",
            Self::SaveIdentity { .. } => "identity-save",
            Self::Backups => "backups",
            Self::MakeBackup => "backup-make",
            Self::RestoreBackup { .. } => "backup-restore",
            Self::DeleteBackup { .. } => "backup-delete",
            Self::Erase { .. } => "erase",
            Self::Clients => "clients",
            Self::SetScopes { .. } => "client-scopes",
            Self::RemoveClient { .. } => "client-remove",
            Self::Diagnostics => "diagnostics",
        }
    }
}

#[derive(Debug, Serialize)]
struct Identity {
    name: Option<String>,
    email: Option<String>,
}

/// An identifier that the Engine gave. It must not be able to pass for an option of a command.
fn identifier(id: &str) -> Result<&str, Problem> {
    let plain = !id.is_empty()
        && !id.starts_with('-')
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    plain
        .then_some(id)
        .ok_or_else(|| Problem::new(problem::SERVICE_FAILED, "the identifier is not valid"))
}

/// The list `name` of a document.
fn list(document: &Value, name: &str) -> Result<Value, Problem> {
    document
        .get(name)
        .filter(|value| value.is_array())
        .cloned()
        .ok_or_else(|| service::not_understood(&document.to_string()))
}

/// Refuses while a refresh runs or waits: a restore or an erase would pull the data from under it.
fn refuse_during_refresh(setup: &Setup) -> Result<(), Problem> {
    let state = service::read_state(setup)?;
    let busy = state
        .and_then(|state| state.engine)
        .is_some_and(|engine| engine.refresh_running || engine.refreshes_waiting > 0);
    if busy {
        return Err(Problem::new(problem::BUSY, "a refresh runs or waits"));
    }
    Ok(())
}

/// Answers one request. The answer is a JSON value that the screen knows by the request's kind.
pub fn answer(setup: &Setup, request: &Request, note: &dyn Fn(&str)) -> Result<Value, Problem> {
    let run = |arguments: &[&str]| service::ian_document(setup, arguments, Keep::All, note);
    match request {
        Request::Identity => {
            let user = service::ian_document(setup, &["user", "show"], Keep::Nothing, note)?;
            let text = |name: &str| user.get(name).and_then(Value::as_str).map(str::to_string);
            Ok(json!(Identity {
                name: text("name"),
                email: text("email"),
            }))
        }
        Request::SaveIdentity { name, email } => {
            let name = format!("--name={}", name.trim());
            let email = format!("--email={}", email.trim());
            service::ian_document(setup, &["user", "set", &name, &email], Keep::Nothing, note)?;
            Ok(Value::Null)
        }
        Request::Backups => list(&run(&["db", "backups"])?, "backups"),
        Request::MakeBackup => {
            run(&["db", "backup"])?;
            Ok(Value::Null)
        }
        Request::RestoreBackup { id } => {
            let id = identifier(id)?;
            refuse_during_refresh(setup)?;
            run(&["db", "restore", id, "--yes"])?;
            Ok(Value::Null)
        }
        Request::DeleteBackup { id } => {
            run(&["db", "backup-delete", identifier(id)?, "--yes"])?;
            Ok(Value::Null)
        }
        Request::Erase { delete_backups } => {
            refuse_during_refresh(setup)?;
            let mut arguments = vec!["db", "erase", "--yes"];
            if *delete_backups {
                arguments.push("--delete-backups");
            }
            run(&arguments)?;
            Ok(Value::Null)
        }
        Request::Clients => list(&run(&["client", "list"])?, "clients"),
        Request::SetScopes { client_id, scopes } => {
            let mut arguments = vec!["client", "scopes", identifier(client_id)?];
            for scope in scopes {
                let known = SCOPES.iter().find(|known| *known == scope).ok_or_else(|| {
                    Problem::new(problem::SERVICE_FAILED, "the permission is not known")
                })?;
                arguments.push("--scope");
                arguments.push(known);
            }
            run(&arguments)?;
            Ok(Value::Null)
        }
        Request::RemoveClient { client_id } => {
            run(&["client", "remove", identifier(client_id)?])?;
            Ok(Value::Null)
        }
        Request::Diagnostics => {
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|elapsed| elapsed.as_secs())
                .unwrap_or_default();
            let file = setup.logs.join(format!("diagnostics-{stamp}.json"));
            std::fs::create_dir_all(&setup.logs)
                .map_err(|error| Problem::new(problem::LOCAL_FILES, error.to_string()))?;
            let path = file.display().to_string();
            service::ian_output(
                setup,
                &["service", "diagnostics", "--output", &path],
                Keep::All,
                note,
            )?;
            Ok(json!(path))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_identifier_cannot_pass_for_an_option() {
        assert!(identifier("bk-20261201T120000Z").is_ok());
        assert!(identifier("809c572c-fa5f-41cd-b969-013b512d0c5b").is_ok());
        for bad in ["", "--yes", "-x", "a b", "a;b"] {
            assert!(identifier(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_reads_may_run_beside_another_action() {
        assert!(!Request::Backups.changes());
        assert!(!Request::Identity.changes());
        assert!(Request::MakeBackup.changes());
        assert!(
            Request::Erase {
                delete_backups: false
            }
            .changes()
        );
    }

    /// A stand-in `ian` that keeps its arguments and prints a document.
    #[cfg(unix)]
    fn fake_engine(name: &str, document: &str) -> (Setup, std::path::PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let folder = crate::catalogue::tests::test_folder(name);
        let setup = crate::actions::tests::fake_setup(&folder, crate::places::System::Linux);
        let bin = setup.runtime.join("installs/1/venv/bin");
        std::fs::create_dir_all(&bin).unwrap();
        std::fs::write(
            setup.runtime.join("current.json"),
            r#"{"install": "1", "engine_version": "1.4.0"}"#,
        )
        .unwrap();
        let seen = folder.join("seen");
        let ian = bin.join("ian");
        std::fs::write(
            &ian,
            format!(
                "#!/bin/sh\necho \"$@\" >> '{}'\ncat <<'END'\n{document}\nEND\n",
                seen.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&ian, std::fs::Permissions::from_mode(0o755)).unwrap();
        (setup, seen)
    }

    #[cfg(unix)]
    #[test]
    fn the_identity_reaches_the_engine_and_no_log() {
        let (setup, seen) = fake_engine("care-identity", "{}");
        let log = std::sync::Mutex::new(Vec::<String>::new());
        let note = |text: &str| log.lock().unwrap().push(text.to_string());

        answer(
            &setup,
            &Request::SaveIdentity {
                name: "A Person".into(),
                email: "a@example.com".into(),
            },
            &note,
        )
        .unwrap();

        assert_eq!(
            std::fs::read_to_string(seen).unwrap(),
            "user set --name=A Person --email=a@example.com --json\n"
        );
        assert!(log.lock().unwrap().is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn an_erase_keeps_the_backups_unless_asked() {
        let (setup, seen) =
            fake_engine("care-erase", "{\"running\": false, \"login_start\": false}");
        let note = |_: &str| {};

        answer(
            &setup,
            &Request::Erase {
                delete_backups: false,
            },
            &note,
        )
        .unwrap();
        answer(
            &setup,
            &Request::Erase {
                delete_backups: true,
            },
            &note,
        )
        .unwrap();

        assert_eq!(
            std::fs::read_to_string(seen).unwrap(),
            "service status --json\ndb erase --yes --json\nservice status --json\ndb erase --yes --delete-backups --json\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_running_refresh_stops_a_restore_before_any_change() {
        let (setup, seen) = fake_engine(
            "care-busy",
            "{\"running\": true, \"login_start\": false, \"engine\": {\"running_refresh_id\": \"x\", \"queued_refresh_ids\": []}}",
        );

        let refused = answer(
            &setup,
            &Request::RestoreBackup { id: "bk-1".into() },
            &|_| {},
        )
        .unwrap_err();

        assert_eq!(refused.reason, problem::BUSY);
        assert_eq!(
            std::fs::read_to_string(seen).unwrap(),
            "service status --json\n"
        );
    }
}
