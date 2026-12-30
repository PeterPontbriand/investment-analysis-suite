//! The real install check: the test catalogue, the real engine release and the real `uv`.
//!
//! It needs the internet and the bundled `uv` (`pnpm uv:fetch`, or `IAS_UV`), so it is ignored by default:
//! `cargo test -- --ignored a_real`. Every folder the engine writes to is a temporary one, and the start at login is
//! never turned on. On Linux and macOS the shell profiles go into a temporary home; on Windows the user's `Path`
//! value gets the shim folder and loses it again at the removal.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;

use crate::actions::{Action, Canceller, Reporter, Setup, run_action};
use crate::adapter;
use crate::catalogue::{self, TEST_PUBLIC_KEY};
use crate::download::HttpFetcher;
use crate::places::{self, RUNTIME_VARIABLE};

struct Print;

impl Reporter for Print {
    fn step(&mut self, name: &str, _fields: &Value) {
        println!("step {name}");
    }
}

fn bundled_uv_for_tests() -> PathBuf {
    if let Ok(chosen) = std::env::var("IAS_UV") {
        return PathBuf::from(chosen);
    }
    let binaries = Path::new(env!("CARGO_MANIFEST_DIR")).join("binaries");
    fs::read_dir(&binaries)
        .expect("run `pnpm uv:fetch` first, or set IAS_UV")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| {
            path.file_name().is_some_and(|name| {
                name.to_string_lossy().starts_with("uv-")
                    && !name.to_string_lossy().ends_with(".sha256")
            })
        })
        .expect("no uv in src-tauri/binaries")
}

#[test]
#[ignore = "needs the internet and the bundled uv"]
fn a_real_install_update_adapter_and_removal() {
    let root = std::env::temp_dir().join(format!("ias-real-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let runtime = root.join("runtime");
    let mut environment = places::environment();
    for (name, folder) in [
        (RUNTIME_VARIABLE, "runtime"),
        ("IAN_CONFIG_DIR", "config"),
        ("IAN_DATA_DIR", "data"),
        ("IAN_LOG_DIR", "logs"),
        ("IAN_MCP_CONFIG_DIR", "mcp-config"),
    ] {
        environment.insert(name.to_string(), root.join(folder).display().to_string());
    }
    if cfg!(windows) {
        environment.insert(
            "APPDATA".to_string(),
            root.join("appdata").display().to_string(),
        );
    } else {
        let home = root.join("home");
        fs::create_dir_all(&home).unwrap();
        environment.insert("HOME".to_string(), home.display().to_string());
    }
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../test-catalogue");
    let bytes = fs::read(folder.join("catalogue.json")).unwrap();
    let signature = fs::read(folder.join("catalogue.json.sig")).unwrap();
    let catalogue = catalogue::open(
        &bytes,
        &signature,
        Some(TEST_PUBLIC_KEY),
        &root.join("sequence"),
    )
    .expect("the test catalogue");
    let version = catalogue
        .program(catalogue::ENGINE)
        .unwrap()
        .version
        .clone();
    let setup = Setup {
        system: places::System::this(),
        machine: Arc::new(crate::apps::RealMachine),
        executable: PathBuf::new(),
        runtime: runtime.clone(),
        logs: root.join("suite-logs"),
        uv: Some(bundled_uv_for_tests()),
        environment,
        platform: catalogue::current_platform(),
        fetcher: Arc::new(HttpFetcher),
    };
    let canceller = Canceller::default();
    let act = |action: Action, adapter_installed: bool| {
        let finished = run_action(
            &setup,
            &catalogue,
            action,
            adapter_installed,
            &mut Print,
            &canceller,
        );
        assert!(
            finished.ok,
            "{action:?} failed: {finished:?}\n{}",
            fs::read_to_string(&finished.log).unwrap_or_default()
        );
        finished
    };

    let installed = act(
        Action::Install {
            adapter: false,
            login_start: false,
        },
        false,
    );
    assert_eq!(installed.result["engine_version"], version.as_str());
    let engine = places::installed_engine(&runtime).expect("current.json after the install");
    assert_eq!(
        (engine.version.as_str(), engine.adapter),
        (version.as_str(), false)
    );

    act(Action::AdapterAdd, false);
    assert!(places::installed_engine(&runtime).unwrap().adapter);

    act(Action::AdapterRemove, true);
    assert!(!places::installed_engine(&runtime).unwrap().adapter);

    let act_result = act(
        Action::Update {
            adapter: true,
            wait: false,
        },
        false,
    );
    assert!(places::installed_engine(&runtime).unwrap().adapter);
    // The update set the adapter up itself, and the entry names the stable shim in the runtime folder.
    assert_eq!(
        act_result.result["adapter_setup"]["outcome"]
            .as_str()
            .map(|outcome| outcome == "registered" || outcome == "already_set_up"),
        Some(true),
        "{:?}",
        act_result.result
    );
    // The Engine's service: its state, then stop, start and restart. The start at sign-in is only turned off.
    let running = || {
        crate::service::read_state(&setup)
            .expect("the service state")
            .expect("an installed engine")
            .running
    };
    assert!(running());
    act(Action::ServiceStop { force: false }, true);
    assert!(!running());
    act(Action::ServiceStart, true);
    assert!(running());
    act(Action::ServiceRestart { force: false }, true);
    assert!(running());
    act(Action::LoginStart { enabled: false }, true);

    let lines = adapter::lines_for_other_apps(&setup).expect("the lines for other apps");
    let lines: Value = serde_json::from_str(&lines).unwrap();
    let shim = adapter::shim_path(&runtime, setup.system)
        .display()
        .to_string();
    let quoted = serde_json::to_string(&shim).unwrap();
    assert!(
        lines["mcpServers"][adapter::SERVER_NAME]
            .to_string()
            .contains(&quoted),
        "the entry does not name {shim}: {lines}"
    );
    let status = adapter::overview(&setup);
    assert!(
        status.supported && status.connected,
        "the adapter is not connected: {status:?}"
    );
    act(
        Action::DataUse {
            mode: adapter::DataUseMode::Share,
        },
        true,
    );
    assert_eq!(adapter::overview(&setup).data_use.as_deref(), Some("share"));
    if setup.system != places::System::Linux {
        let folder = adapter::claude_folder(&setup.environment, setup.system).unwrap();
        fs::create_dir_all(&folder).unwrap();
        act(Action::ClaudeDesktopAdd, true);
        assert!(adapter::overview(&setup).claude_added);
        act(Action::AdapterRemove, true);
        assert!(!adapter::overview(&setup).claude_added);
    }

    act(Action::Remove { force: false }, true);
    assert_eq!(places::installed_engine(&runtime), None);
    assert!(!runtime.exists(), "the runtime folder is still there");
    let _ = fs::remove_dir_all(&root);
}
