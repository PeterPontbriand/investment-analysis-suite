//! The care of the installed Engine's data and settings: the one-time update of the saved data, the SEC identity, the
//! backups, the connected applications and the diagnostic report.
//!
//! Every step is one of the Engine's own `ian` commands. The Suite Manager never opens the Engine's database or files
//! and never calls its API. The SEC identity is personal data, so no log holds the commands or answers that carry it.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::actions::Setup;
use crate::problem::{self, Problem};
use crate::service::{self, Keep};

/// How long the update of the saved data may run: the Engine makes and checks a backup first.
const UPGRADE_TIME: Duration = Duration::from_secs(600);
/// How long reading the state of the saved data may take.
const STATUS_TIME: Duration = Duration::from_secs(90);
/// The state in which `ian db status` says that the saved data needs its one-time update.
const UPGRADE_REQUIRED: &str = "upgrade_required";
/// The words with which the Engine refuses a command on a computer that uses an Engine host, before the host's name.
const USES_HOST: &str = "uses the Engine host ";
/// The words that follow the host's name in that refusal.
const AFTER_HOST: &str = ", and `ian ";

/// The permissions a client can hold, as the Engine names them.
const SCOPES: [&str; 5] = ["read", "analyze", "edit", "admin", "engine_admin"];

/// What the screen asks for.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Request {
    Database,
    UpgradeDatabase,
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
        !matches!(
            self,
            Self::Database | Self::Identity | Self::Backups | Self::Clients
        )
    }

    pub fn name(&self) -> &'static str {
        match self {
            Self::Database => "database",
            Self::UpgradeDatabase => "database-upgrade",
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

/// What the screen knows about the saved data.
#[derive(Debug, Serialize)]
struct Database {
    upgrade_needed: bool,
    /// The Engine host whose data the applications on this computer use; `None` when they use this computer's own.
    host: Option<String>,
}

/// The state of the saved data. `ian db status` ends without success for every state but ready, so the document
/// counts, not the exit code. A computer that uses an Engine host refuses the command: its data is on the host.
fn database(setup: &Setup, note: &dyn Fn(&str)) -> Result<Database, Problem> {
    let printed = service::ian_run(
        setup,
        &["db", "status", "--json"],
        STATUS_TIME,
        Keep::All,
        note,
    )?;
    let document = service::last_object(&printed.stdout);
    if let Some(state) = document.as_ref().and_then(|d| d.get("state")?.as_str()) {
        return Ok(Database {
            upgrade_needed: state == UPGRADE_REQUIRED,
            host: None,
        });
    }
    if let Some((_, rest)) = printed.stderr.split_once(USES_HOST)
        && let Some((name, _)) = rest.split_once(AFTER_HOST)
    {
        return Ok(Database {
            upgrade_needed: false,
            host: Some(name.to_string()),
        });
    }
    Err(Problem::new(
        problem::SERVICE_FAILED,
        format!("{}{}", printed.stdout.trim(), printed.stderr.trim()),
    ))
}

/// Updates the saved data after the Engine made a backup of it. It runs only when the data needs the update, because
/// `ian db upgrade` would also create a database that does not exist yet, which the Suite Manager never does.
fn upgrade_database(setup: &Setup, note: &dyn Fn(&str)) -> Result<(), Problem> {
    refuse_during_refresh(setup)?;
    if !database(setup, note)?.upgrade_needed {
        return Ok(());
    }
    let printed = service::ian_run(
        setup,
        &["db", "upgrade", "--json"],
        UPGRADE_TIME,
        Keep::All,
        note,
    )?;
    if printed.success {
        return Ok(());
    }
    let busy = service::last_object(&printed.stdout)
        .and_then(|d| Some(d.get("reason_code")?.as_str()? == "database_busy"))
        .unwrap_or(false);
    Err(Problem::new(
        if busy {
            problem::BUSY
        } else {
            problem::SERVICE_FAILED
        },
        format!("{}{}", printed.stdout.trim(), printed.stderr.trim()),
    ))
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

/// Refuses while a refresh runs or waits: an update, a restore or an erase would pull the data from under it.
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
        Request::Database => Ok(json!(database(setup, note)?)),
        Request::UpgradeDatabase => {
            upgrade_database(setup, note)?;
            Ok(Value::Null)
        }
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
        assert!(!Request::Database.changes());
        assert!(Request::UpgradeDatabase.changes());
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

    /// A stand-in `ian` that keeps its arguments and answers as `script` says.
    #[cfg(unix)]
    fn scripted_engine(name: &str, script: &str) -> (Setup, std::path::PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let (setup, seen) = fake_engine(name, "{}");
        let ian = setup.runtime.join("installs/1/venv/bin/ian");
        std::fs::write(
            &ian,
            format!("#!/bin/sh\necho \"$@\" >> '{}'\n{script}\n", seen.display()),
        )
        .unwrap();
        std::fs::set_permissions(&ian, std::fs::Permissions::from_mode(0o755)).unwrap();
        (setup, seen)
    }

    /// `ian` for data that needs its update: the status ends without success, the update with it.
    #[cfg(unix)]
    const OUTDATED: &str = r#"case "$1 $2" in
"db status") echo '{"status":"success","state":"upgrade_required"}'; exit 1 ;;
"db upgrade") echo '{"status":"success","state":"upgraded"}' ;;
*) echo '{"running": false, "login_start": false}' ;;
esac"#;

    #[cfg(unix)]
    #[test]
    fn outdated_data_is_updated_after_a_refresh_check_and_a_status_read() {
        let (setup, seen) = scripted_engine("care-upgrade", OUTDATED);

        let state = answer(&setup, &Request::Database, &|_| {}).unwrap();
        assert_eq!(state, json!({"upgrade_needed": true, "host": null}));
        answer(&setup, &Request::UpgradeDatabase, &|_| {}).unwrap();

        assert_eq!(
            std::fs::read_to_string(seen).unwrap(),
            "db status --json\nservice status --json\ndb status --json\ndb upgrade --json\n"
        );
    }

    /// The Suite Manager never creates a database, which `ian db upgrade` would do for a missing one.
    #[cfg(unix)]
    #[test]
    fn nothing_is_updated_when_there_is_no_database() {
        let (setup, seen) = scripted_engine(
            "care-no-database",
            r#"case "$1" in
db) echo '{"status":"success","state":"missing"}'; exit 1 ;;
*) echo '{"running": false, "login_start": false}' ;;
esac"#,
        );

        answer(&setup, &Request::UpgradeDatabase, &|_| {}).unwrap();

        assert_eq!(
            std::fs::read_to_string(seen).unwrap(),
            "service status --json\ndb status --json\n"
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_computer_that_uses_an_engine_host_names_the_host() {
        let (setup, _) = scripted_engine(
            "care-host",
            r#"echo 'This computer uses the Engine host Study PC, and `ian db` would use this computer'"'"'s own data, so it does not run.' >&2; exit 1"#,
        );

        let state = answer(&setup, &Request::Database, &|_| {}).unwrap();

        assert_eq!(state, json!({"upgrade_needed": false, "host": "Study PC"}));
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_update_says_what_the_engine_said() {
        let (setup, _) = scripted_engine(
            "care-upgrade-failed",
            r#"case "$1 $2" in
"db status") echo '{"state":"upgrade_required"}'; exit 1 ;;
"db upgrade") echo '{"status":"error","reason_code":"database_backup_failed"}'; exit 1 ;;
*) echo '{"running": false, "login_start": false}' ;;
esac"#,
        );

        let failed = answer(&setup, &Request::UpgradeDatabase, &|_| {}).unwrap_err();

        assert_eq!(failed.reason, problem::SERVICE_FAILED);
        assert!(failed.detail.contains("database_backup_failed"));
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
