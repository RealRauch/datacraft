//! Value key sets for uniqueness validation (phase 153, step 153.2; item
//! M172; the L30 split of `rows_validation.rs`).

use std::collections::HashSet;

use datacraft_core::port::PortError;
use datacraft_core::schema::{FieldDef, FieldValue, IndexMode, TableDef};

/// One encoded non-null value (a stable hash key, never a storage image).
pub(super) type ValueKey = Vec<u8>;

/// Builds one unique-column key set per `NoDuplicates` field plus the
/// table-level primary-key set from `rows`.
pub(super) struct KeySets {
    pub(super) unique: Vec<(usize, FieldDef, HashSet<ValueKey>)>,
    pub(super) key: Vec<usize>,
    pub(super) key_set: HashSet<Vec<ValueKey>>,
}

impl KeySets {
    pub(super) fn build(definition: &TableDef, rows: &[Vec<FieldValue>]) -> Self {
        let unique: Vec<(usize, FieldDef, HashSet<ValueKey>)> = unique_columns(definition)
            .into_iter()
            .map(|(column, field)| (column, field.clone(), HashSet::new()))
            .collect();
        let key = key_columns(definition);
        let mut sets = Self {
            unique,
            key,
            key_set: HashSet::new(),
        };
        for row in rows {
            sets.insert(row);
        }
        sets
    }

    pub(super) fn insert(&mut self, values: &[FieldValue]) {
        for (column, _, set) in &mut self.unique {
            if let Some(key) = values.get(*column).and_then(encode_value) {
                set.insert(key);
            }
        }
        if let Some(key) = self.key_tuple(values) {
            self.key_set.insert(key);
        }
    }

    pub(super) fn remove(&mut self, values: &[FieldValue]) {
        for (column, _, set) in &mut self.unique {
            if let Some(key) = values.get(*column).and_then(encode_value) {
                set.remove(&key);
            }
        }
        if let Some(key) = self.key_tuple(values) {
            self.key_set.remove(&key);
        }
    }

    fn key_tuple(&self, values: &[FieldValue]) -> Option<Vec<ValueKey>> {
        // A table without a primary key fabricates no tuple (step 157.1,
        // item M187): an empty tuple would be stored by the first insert
        // and matched by every later check — the empty-key violation on
        // a keyless table. The single-row check_row_against_key early
        // return carries the same guard.
        if self.key.is_empty() {
            return None;
        }
        let mut tuple = Vec::with_capacity(self.key.len());
        for column in &self.key {
            tuple.push(values.get(*column).and_then(encode_value)?);
        }
        Some(tuple)
    }

    pub(super) fn check(
        &self,
        definition: &TableDef,
        values: &[FieldValue],
    ) -> Result<(), PortError> {
        for (column, field, set) in &self.unique {
            if let Some(key) = values.get(*column).and_then(encode_value)
                && set.contains(&key)
            {
                return Err(duplicate_error(
                    definition,
                    field,
                    values.get(*column).unwrap_or(&FieldValue::Null),
                ));
            }
        }
        if let Some(tuple) = self.key_tuple(values)
            && self.key_set.contains(&tuple)
        {
            return Err(primary_key_error(definition, &self.key, values));
        }
        Ok(())
    }
}

/// Fields carrying a `NoDuplicates` index.
pub(super) fn unique_columns(definition: &TableDef) -> Vec<(usize, &FieldDef)> {
    definition
        .fields
        .iter()
        .enumerate()
        .filter(|(_, field)| field.properties.indexed == IndexMode::NoDuplicates)
        .collect()
}

/// Column positions of the table-level primary key in key order (H71).
pub(super) fn key_columns(definition: &TableDef) -> Vec<usize> {
    definition
        .primary_key
        .iter()
        .filter_map(|name| {
            definition
                .fields
                .iter()
                .position(|field| field.name.eq_ignore_ascii_case(name))
        })
        .collect()
}

/// Rejects a candidate row whose non-null primary-key tuple already exists.
pub(super) fn check_row_against_key(
    definition: &TableDef,
    key: &[usize],
    candidate: &[FieldValue],
    existing: &[FieldValue],
) -> Result<(), PortError> {
    if key.is_empty() {
        return Ok(());
    }
    let mut same = true;
    for column in key {
        let new = candidate.get(*column).unwrap_or(&FieldValue::Null);
        let old = existing.get(*column).unwrap_or(&FieldValue::Null);
        if matches!(new, FieldValue::Null) || matches!(old, FieldValue::Null) || new != old {
            same = false;
            break;
        }
    }
    if same {
        return Err(primary_key_error(definition, key, candidate));
    }
    Ok(())
}

/// Rejects a non-null duplicate value on any unique index.
pub(super) fn check_row_against(
    definition: &TableDef,
    unique: &[(usize, &FieldDef)],
    candidate: &[FieldValue],
    existing: &[FieldValue],
) -> Result<(), PortError> {
    for (column, field) in unique {
        let new = candidate.get(*column).unwrap_or(&FieldValue::Null);
        let old = existing.get(*column).unwrap_or(&FieldValue::Null);
        if !matches!(new, FieldValue::Null) && !matches!(old, FieldValue::Null) && new == old {
            return Err(duplicate_error(definition, field, new));
        }
    }
    Ok(())
}

pub(super) fn duplicate_error(
    definition: &TableDef,
    field: &FieldDef,
    value: &FieldValue,
) -> PortError {
    PortError::WriteFailed {
        detail: format!(
            "table {:?}: value {:?} violates the unique index on field {:?}",
            definition.name, value, field.name
        ),
    }
}

pub(super) fn primary_key_error(
    definition: &TableDef,
    key: &[usize],
    candidate: &[FieldValue],
) -> PortError {
    let values: Vec<&FieldValue> = key
        .iter()
        .map(|column| candidate.get(*column).unwrap_or(&FieldValue::Null))
        .collect();
    PortError::WriteFailed {
        detail: format!(
            "table {:?}: the primary key values {values:?} violate the primary key (unique index)",
            definition.name
        ),
    }
}

/// Stable hash key of one non-null value. The encoding never reaches
/// storage; it only compares values with the same equality the previous
/// direct `==` checks used.
pub(super) fn encode_value(value: &FieldValue) -> Option<ValueKey> {
    let mut out = Vec::new();
    match value {
        FieldValue::Null => return None,
        FieldValue::Boolean(bit) => {
            out.push(0);
            out.push(u8::from(*bit));
        }
        FieldValue::Integer(number) => {
            out.push(1);
            out.extend_from_slice(&number.to_le_bytes());
        }
        FieldValue::Float(number) => {
            out.push(2);
            out.extend_from_slice(&number.to_bits().to_le_bytes());
        }
        FieldValue::Currency(scaled) => {
            out.push(3);
            out.extend_from_slice(&scaled.to_le_bytes());
        }
        FieldValue::DateTime(date) => {
            out.push(4);
            out.extend_from_slice(&date.to_bits().to_le_bytes());
        }
        FieldValue::Decimal(scaled) => {
            out.push(5);
            out.extend_from_slice(&scaled.to_le_bytes());
        }
        FieldValue::Text(text) => {
            out.push(6);
            out.extend_from_slice(text.as_bytes());
        }
        FieldValue::Binary(bytes) => {
            out.push(7);
            out.extend_from_slice(bytes);
        }
        FieldValue::Guid(bytes) => {
            out.push(8);
            out.extend_from_slice(bytes);
        }
        FieldValue::Complex(records) => {
            out.push(9);
            out.extend_from_slice(format!("{records:?}").as_bytes());
        }
    }
    Some(out)
}
