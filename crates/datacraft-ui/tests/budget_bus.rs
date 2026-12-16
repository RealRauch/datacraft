//! The budget refusal through the bus (step 157.2, item L94): the
//! driver's open failure reaches every client as one `Event::Failed`
//! carrying the same locatable reason — this pin composes the real
//! detecting port over the CSV driver with an injected budget and
//! dispatches `OpenDatabase`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use datacraft_core::command::Command;
use datacraft_core::core::Core;
use datacraft_core::event::Event;
use datacraft_csv::CsvPort;
use datacraft_storage::detecting::DetectingPort;
use datacraft_ui::app::App;

fn scratch_path(stem: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "datacraft-ui-budget-{}-{n}-{stem}",
        std::process::id()
    ))
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn csv_database() -> Scratch {
    let dir = scratch_path("data");
    std::fs::create_dir_all(&dir).expect("create the directory");
    std::fs::write(
        dir.join("people.csv"),
        "name,city\nada,london\ngrace,berlin\n",
    )
    .expect("write the csv file");
    Scratch(dir)
}

/// The composed bus answers the oversized source with the same
/// locatable reason the driver built - the UI, the CLI and MCP render
/// this one string through their existing failure paths.
#[test]
fn the_bus_carries_the_budget_reason_as_one_failed_event() {
    let scratch = csv_database();
    let size = std::fs::metadata(scratch.0.join("people.csv"))
        .expect("metadata")
        .len();
    let port = DetectingPort::new().with_fallback(|| Box::new(CsvPort::new().with_budget(16)));
    let mut core = Core::new(Box::new(port));
    let events = core.dispatch(Command::OpenDatabase {
        path: scratch.0.clone(),
        password: None,
        source: None,
    });
    let failure = events
        .iter()
        .find_map(|event| match event {
            Event::Failed { code, reason } => Some((code, reason)),
            _ => None,
        })
        .expect("the oversized source fails the open");
    assert!(
        failure.1.contains("people.csv")
            && failure.1.contains(&size.to_string())
            && failure.1.contains("16"),
        "the reason names file, size and limit: {:?}",
        failure.1
    );
}

/// The app-level composition surfaces the same refusal as its last
/// error notice (what the UI status bar and messages dialog render).
#[test]
fn the_app_reports_the_budget_refusal_as_its_last_error() {
    let scratch = csv_database();
    let size = std::fs::metadata(scratch.0.join("people.csv"))
        .expect("metadata")
        .len();
    let mut app = App::new(Box::new(
        DetectingPort::new().with_fallback(|| Box::new(CsvPort::new().with_budget(16))),
    ));
    app.dispatch(Command::OpenDatabase {
        path: scratch.0.clone(),
        password: None,
        source: None,
    });
    let error = app.last_error().expect("the refusal becomes the error");
    assert!(
        error.contains("people.csv") && error.contains(&size.to_string()) && error.contains("16"),
        "the notice names file, size and limit: {error}"
    );
    assert!(
        app.snapshot().database.is_none(),
        "the oversized source never opens"
    );
}
