//! Query-result empty-state pins (step 156.3, item L91).
//!
//! An empty query result names the cause and the next action: a
//! filtered-to-empty result and an empty source read are worded
//! differently, and a non-empty result stays count-only.

use datacraft_core::command::Command;
use datacraft_core::port::MockPort;
use datacraft_core::qbe::{QbeRow, QbeValue};
use datacraft_core::schema::{FieldDef, FieldKind, NumericKind, TableDef};
use datacraft_ui::app::App;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

fn query_app(rows: usize, criteria: Option<&str>) -> App {
    let table = TableDef::new(
        "Orders",
        vec![
            FieldDef::new(
                "id",
                FieldKind::Number(NumericKind::LongInteger),
            ),
            FieldDef::new("item", FieldKind::Text { max_len: 30 }),
        ],
    );
    let mut port = MockPort::with_tables(vec![table]);
    port.with_row_data(
        "Orders",
        (0..rows)
            .map(|index| {
                vec![
                    datacraft_core::schema::FieldValue::Integer(index as i64),
                    datacraft_core::schema::FieldValue::Text(format!("row{index}")),
                ]
            })
            .collect(),
    );
    let mut app = App::new(Box::new(port));
    app.dispatch(Command::OpenDatabase {
        path: "shop.mdb".into(),
        password: None,
        source: None,
    });
    app.dispatch(Command::CreateQuery { name: "Big".into() });
    let mut cells: Vec<(QbeRow, usize, QbeValue)> = vec![
        (QbeRow::Table, 0, QbeValue::Text("Orders".into())),
        (QbeRow::Field, 0, QbeValue::Text("id".into())),
        (QbeRow::Field, 1, QbeValue::Text("item".into())),
    ];
    if let Some(criteria) = criteria {
        cells.push((QbeRow::Criteria(0), 0, QbeValue::Text(criteria.into())));
    }
    for (row, col, value) in cells {
        app.dispatch(Command::SetQbeCell {
            query: "Big".into(),
            row,
            col,
            value,
        });
    }
    app.dispatch(Command::OpenObjectInMode {
        object: datacraft_core::ObjectId::new(datacraft_core::ObjectKind::Query, "Big"),
        mode: datacraft_core::state::TabMode::Datasheet,
    });
    app
}

fn results_harness(app: App) -> Harness<'static, App> {
    Harness::new_ui_state(
        move |ui, app: &mut App| {
            datacraft_ui::theme::fonts::install(ui.ctx());
            datacraft_ui::theme::apply(ui.ctx());
            let Some(tab) = app.snapshot().tabs.first().cloned() else {
                return;
            };
            datacraft_ui::workspace::workspace_ui(app, ui);
        },
        app,
    )
}

fn tree_text(harness: &Harness<'static, App>) -> String {
    let mut text = Vec::new();
    for node in harness.root().children_recursive() {
        let node = node.accesskit_node();
        if let Some(label) = node
            .label()
            .as_deref()
            .or(node.value().as_deref())
            .map(str::to_owned)
        {
            text.push(label);
        }
    }
    text.join("|")
}

/// A query whose criteria filter everything out says so and names the
/// next action — clearing or editing the criteria (L91).
#[test]
fn a_filtered_to_empty_result_names_the_criteria_and_the_next_action() {
    let mut harness = results_harness(query_app(3, Some("= 99")));
    harness.run();
    harness.run();

    let text = tree_text(&harness);
    assert!(
        text.contains("No row matched the query's criteria"),
        "the criteria case names its cause: {text}"
    );
    assert!(
        text.contains("Clear or edit them in the query design"),
        "the sentence names the next action: {text}"
    );
    assert!(
        !text.contains("has no rows yet"),
        "the filtered case must not read as an empty source: {text}"
    );
}

/// A criteria-free query over an empty source says the source has no
/// rows and points at the table (L91) — worded differently from the
/// filtered case.
#[test]
fn an_empty_source_read_names_the_source_and_the_table() {
    let mut harness = results_harness(query_app(0, None));
    harness.run();
    harness.run();

    let text = tree_text(&harness);
    assert!(
        text.contains("has no rows yet"),
        "the empty-source case names its cause: {text}"
    );
    assert!(
        text.contains("Orders"),
        "the sentence names the source table: {text}"
    );
    assert!(
        !text.contains("No row matched"),
        "the empty source must not read as a criteria miss: {text}"
    );
}

/// A non-empty result keeps the count-only label — no sentence (L91).
#[test]
fn a_nonempty_result_stays_count_only() {
    let mut harness = results_harness(query_app(3, None));
    harness.run();
    harness.run();

    let text = tree_text(&harness);
    assert!(
        text.contains("3 result rows"),
        "the count label stays: {text}"
    );
    assert!(
        !text.contains("has no rows yet") && !text.contains("No row matched"),
        "a non-empty result carries no empty-state sentence: {text}"
    );
}
