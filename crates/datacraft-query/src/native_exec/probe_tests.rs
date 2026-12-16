//! Probe-driven join contracts (phase 154, step 154.1; item M175):
//! choosing the smaller driving side, probing the indexed partner and
//! falling back to a full scan only when no index applies.

use std::rc::Rc;

use crate::native_query::{
    NativeJoin, NativeJoinKind, NativeQuery, NativeQueryColumn, NativeQueryKind,
};
use datacraft_types::{FieldDef, FieldKind, FieldValue, NumericKind, TableDef};

use super::{NativeExecError, RowSource, run_with_source};

fn table(name: &str) -> TableDef {
    TableDef::new(
        name,
        vec![FieldDef::new(
            "id",
            FieldKind::Number(NumericKind::LongInteger),
        )],
    )
}

fn column(expression: &str) -> NativeQueryColumn {
    NativeQueryColumn {
        table: None,
        field: None,
        expression: Some(expression.to_owned()),
        descending: false,
    }
}

fn joined_query(left: &str, right: &str, kind: NativeJoinKind) -> NativeQuery {
    let mut native = NativeQuery {
        name: "Q".to_owned(),
        kind: NativeQueryKind::Select,
        tables: vec![left.to_owned(), right.to_owned()],
        columns: vec![
            column(&format!("{left}.id")),
            column(&format!("{right}.id")),
        ],
        criteria: Vec::new(),
        group_by: Vec::new(),
        having: Vec::new(),
        joins: Vec::new(),
        order_by: Vec::new(),
        select_flags: 0,
        parameters: Vec::new(),
    };
    native.joins.push(NativeJoin {
        expression: format!("{left}.id = {right}.id"),
        kind,
    });
    native
}

fn rows(values: &[i64]) -> Vec<Vec<FieldValue>> {
    values
        .iter()
        .map(|value| vec![FieldValue::Integer(*value)])
        .collect()
}

struct FakeSource {
    rows: Vec<(String, Vec<Vec<FieldValue>>)>,
    probes: Vec<(String, String, FieldValue, Vec<Vec<FieldValue>>)>,
    estimates: Vec<(String, usize)>,
    scans: Vec<String>,
    probe_calls: usize,
    fail_probe: bool,
}

impl FakeSource {
    fn new() -> Self {
        Self {
            rows: Vec::new(),
            probes: Vec::new(),
            estimates: Vec::new(),
            scans: Vec::new(),
            probe_calls: 0,
            fail_probe: false,
        }
    }

    fn with_rows(mut self, table: &str, rows: Vec<Vec<FieldValue>>) -> Self {
        self.rows.push((table.to_owned(), rows));
        self
    }

    fn with_probe(
        mut self,
        table: &str,
        column: &str,
        value: FieldValue,
        rows: Vec<Vec<FieldValue>>,
    ) -> Self {
        self.probes
            .push((table.to_owned(), column.to_owned(), value, rows));
        self
    }

    fn with_estimate(mut self, table: &str, estimate: usize) -> Self {
        self.estimates.push((table.to_owned(), estimate));
        self
    }

    fn failing_probe(mut self) -> Self {
        self.fail_probe = true;
        self
    }
}

impl RowSource for FakeSource {
    fn rows(&mut self, table: &TableDef) -> Result<Rc<Vec<Vec<FieldValue>>>, NativeExecError> {
        self.scans.push(table.name.clone());
        let rows = self
            .rows
            .iter()
            .find(|(name, _)| name == &table.name)
            .map(|(_, rows)| rows.clone())
            .unwrap_or_default();
        Ok(Rc::new(rows))
    }

    fn rows_matching(
        &mut self,
        table: &TableDef,
        column: &str,
        value: &FieldValue,
    ) -> Result<Option<Rc<Vec<Vec<FieldValue>>>>, NativeExecError> {
        self.probe_calls += 1;
        if self.fail_probe {
            return Err(NativeExecError::SourceRead {
                table: table.name.clone(),
                detail: "bad probe".to_owned(),
            });
        }
        let found = self
            .probes
            .iter()
            .find(|(candidate, candidate_column, candidate_value, _)| {
                candidate == &table.name
                    && candidate_column.eq_ignore_ascii_case(column)
                    && candidate_value == value
            });
        Ok(found.map(|(_, _, _, rows)| Rc::new(rows.clone())))
    }

    fn row_estimate(&mut self, table: &TableDef) -> usize {
        self.estimates
            .iter()
            .find(|(name, _)| name == &table.name)
            .map_or(usize::MAX, |(_, estimate)| *estimate)
    }
}

#[test]
fn probing_drives_an_inner_join_from_the_smaller_side() {
    let large = table("Large");
    let small = table("Small");
    let mut source = FakeSource::new()
        .with_estimate("Large", 100)
        .with_estimate("Small", 1)
        .with_rows("Large", rows(&(0..100).collect::<Vec<_>>()))
        .with_rows("Small", rows(&[7]))
        .with_probe("Large", "id", FieldValue::Integer(7), rows(&[7]));
    let native = joined_query("Large", "Small", NativeJoinKind::Inner);
    let result =
        run_with_source(&native, &[&large, &small], &mut source).expect("the probed join runs");
    assert_eq!(
        result.rows,
        vec![vec![FieldValue::Integer(7), FieldValue::Integer(7)]]
    );
    assert_eq!(
        source.scans,
        ["Small"],
        "the large partner is never scanned"
    );
    assert_eq!(source.probe_calls, 1);
}

#[test]
fn a_partner_no_larger_than_the_driving_side_is_scanned_once() {
    let a = table("A");
    let b = table("B");
    let mut source = FakeSource::new()
        .with_estimate("A", 2)
        .with_estimate("B", 2)
        .with_rows("A", rows(&[1, 2]))
        .with_rows("B", rows(&[1, 2]));
    let native = joined_query("A", "B", NativeJoinKind::Inner);
    let result = run_with_source(&native, &[&a, &b], &mut source).expect("the small join runs");
    assert_eq!(
        result.rows,
        vec![
            vec![FieldValue::Integer(1), FieldValue::Integer(1)],
            vec![FieldValue::Integer(2), FieldValue::Integer(2)],
        ]
    );
    assert_eq!(source.scans, ["A", "B"]);
    assert_eq!(
        source.probe_calls, 0,
        "no index probes for an equal-size partner"
    );
}

#[test]
fn a_missing_index_falls_back_to_the_full_scan() {
    let large = table("Large");
    let small = table("Small");
    let mut source = FakeSource::new()
        .with_estimate("Large", 100)
        .with_estimate("Small", 1)
        .with_rows("Large", rows(&[6, 7, 8]))
        .with_rows("Small", rows(&[7]));
    let native = joined_query("Large", "Small", NativeJoinKind::Inner);
    let result =
        run_with_source(&native, &[&large, &small], &mut source).expect("the scan join runs");
    assert_eq!(
        result.rows,
        vec![vec![FieldValue::Integer(7), FieldValue::Integer(7)]]
    );
    assert_eq!(source.scans, ["Small", "Large"]);
    assert_eq!(source.probe_calls, 1, "the index seam was asked first");
}

#[test]
fn a_probe_read_error_surfaces_without_a_scan_fallback() {
    let large = table("Large");
    let small = table("Small");
    let mut source = FakeSource::new()
        .with_estimate("Large", 100)
        .with_estimate("Small", 1)
        .with_rows("Large", rows(&[7]))
        .with_rows("Small", rows(&[7]))
        .failing_probe();
    let native = joined_query("Large", "Small", NativeJoinKind::Inner);
    let error = run_with_source(&native, &[&large, &small], &mut source)
        .expect_err("the probe failure must surface");
    assert!(
        matches!(error, NativeExecError::SourceRead { .. }),
        "{error:?}"
    );
    assert_eq!(source.scans, ["Small"]);
    assert!(error.to_string().contains("bad probe"), "{error}");
}

#[test]
fn a_null_join_key_does_not_probe_and_left_extends() {
    let small = table("Small");
    let large = table("Large");
    let mut source = FakeSource::new()
        .with_estimate("Large", 100)
        .with_estimate("Small", 1)
        .with_rows("Small", vec![vec![FieldValue::Null]])
        .with_rows("Large", rows(&(0..100).collect::<Vec<_>>()));
    let native = joined_query("Small", "Large", NativeJoinKind::Left);
    let result =
        run_with_source(&native, &[&small, &large], &mut source).expect("the left join runs");
    assert_eq!(result.rows, vec![vec![FieldValue::Null, FieldValue::Null]]);
    assert_eq!(source.probe_calls, 0, "NULL never matches through an index");
    assert_eq!(source.scans, ["Small"]);
}

#[test]
fn an_outer_join_preserving_the_new_side_scans_it_fully() {
    let small = table("Small");
    let large = table("Large");
    let mut source = FakeSource::new()
        .with_estimate("Large", 100)
        .with_estimate("Small", 1)
        .with_rows("Small", rows(&[1]))
        .with_rows("Large", rows(&[1, 2]));
    let native = joined_query("Small", "Large", NativeJoinKind::Right);
    let result =
        run_with_source(&native, &[&small, &large], &mut source).expect("the right join runs");
    assert_eq!(
        result.rows,
        vec![
            vec![FieldValue::Integer(1), FieldValue::Integer(1)],
            vec![FieldValue::Null, FieldValue::Integer(2)],
        ]
    );
    assert_eq!(source.scans, ["Small", "Large"]);
    assert_eq!(source.probe_calls, 0);
}

#[test]
fn estimates_do_not_pick_a_table_outside_the_leading_join_component() {
    let a = table("A");
    let b = table("B");
    let c = table("C");
    let mut source = FakeSource::new()
        .with_estimate("A", 100)
        .with_estimate("B", 1)
        .with_estimate("C", 1)
        .with_rows("A", rows(&[1]))
        .with_rows("B", rows(&[1]))
        .with_rows("C", rows(&[1]));
    let mut native = NativeQuery {
        name: "Q".to_owned(),
        kind: NativeQueryKind::Select,
        tables: vec!["A".to_owned(), "B".to_owned(), "C".to_owned()],
        columns: vec![column("A.id")],
        criteria: Vec::new(),
        group_by: Vec::new(),
        having: Vec::new(),
        joins: vec![NativeJoin {
            expression: "B.id = C.id".to_owned(),
            kind: NativeJoinKind::Inner,
        }],
        order_by: Vec::new(),
        select_flags: 0,
        parameters: Vec::new(),
    };
    let error = run_with_source(&native, &[&a, &b, &c], &mut source)
        .expect_err("an unconnected join stays refused");
    assert!(error.to_string().contains("does not connect"), "{error}");
    assert_eq!(source.scans, ["A"]);
    native.joins.clear();
}

#[test]
fn source_read_errors_name_their_table() {
    let error = NativeExecError::SourceRead {
        table: "Large".to_owned(),
        detail: "disk gone".to_owned(),
    };
    assert!(error.to_string().contains("Large"), "{error}");
    assert!(error.to_string().contains("disk gone"), "{error}");
}
