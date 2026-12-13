// SPDX-FileCopyrightText: 2026 John Muchovej
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Façade proof: this test defines and stores types using ONLY `bedrock::…`
//! paths — no `bedrock_core` / `bedrock_derive` imports — exercising that the
//! derives' generated `::bedrock::…` code resolves through the single façade.

use bedrock::{Collection, ColumnType, Document, Field, FieldKind, Scalar, StoredValue};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq, Scalar)]
struct MarkId(Uuid);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Scalar)]
#[serde(rename_all = "kebab-case")]
enum TerrainKind {
    ChildOf,
    ReferencesTo,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Document)]
struct ThingData {
    title: String,
    // `u64` is fine *inside* a document (serde handles it); it just can't be a
    // promoted scalar column.
    count: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Document)]
struct Extra {
    note: String,
}

#[derive(Debug, Clone, PartialEq, Collection)]
struct Thing {
    #[bedrock(id)]
    id: MarkId,
    kind: TerrainKind,
    data: ThingData,
    extra: Option<Extra>,
}

#[test]
fn scalar_newtype_forwards_to_inner() {
    assert_eq!(MarkId::KIND, FieldKind::Column(ColumnType::Uuid));

    let id = MarkId(Uuid::from_u128(0x2a));
    let encoded = id.encode().unwrap();
    assert_eq!(MarkId::decode(encoded).unwrap(), id);
}

#[test]
fn scalar_enum_uses_serde_names() {
    assert_eq!(TerrainKind::KIND, FieldKind::Column(ColumnType::Text));

    assert_eq!(
        TerrainKind::ChildOf.encode().unwrap(),
        StoredValue::Text("child-of".into())
    );
    assert_eq!(
        TerrainKind::decode(StoredValue::Text("references-to".into())).unwrap(),
        TerrainKind::ReferencesTo
    );
    assert!(TerrainKind::decode(StoredValue::Text("nope".into())).is_err());
    assert!(TerrainKind::decode(StoredValue::Integer(1)).is_err());
}

#[test]
fn document_roundtrips_through_json() {
    assert_eq!(ThingData::KIND, FieldKind::Document);

    let data = ThingData {
        title: "hello".into(),
        count: 3,
    };
    let encoded = data.encode().unwrap();
    assert!(matches!(encoded, StoredValue::Json(_)));
    assert_eq!(ThingData::decode(encoded).unwrap(), data);
}

#[test]
fn collection_spec_reflects_the_struct() {
    let spec = Thing::spec();
    spec.validate().expect("derived spec is valid");

    assert_eq!(spec.name, "thing");
    assert_eq!(spec.id.field, "id");
    assert_eq!(spec.id.column_type, ColumnType::Uuid);

    let columns: Vec<_> = spec.columns().map(|f| f.name.as_str()).collect();
    let documents: Vec<_> = spec.documents().map(|f| f.name.as_str()).collect();
    assert_eq!(columns, ["id", "kind"]);
    assert_eq!(documents, ["data", "extra"]);

    assert!(spec.field("extra").unwrap().nullable);
    assert!(!spec.field("data").unwrap().nullable);
}

#[test]
fn collection_row_roundtrips() {
    let thing = Thing {
        id: MarkId(Uuid::from_u128(42)),
        kind: TerrainKind::ChildOf,
        data: ThingData {
            title: "t".into(),
            count: 1,
        },
        extra: None,
    };

    let row = thing.to_row().unwrap();
    assert_eq!(row.len(), 4);
    // extra is None → NULL in the wire form.
    assert_eq!(row[3], StoredValue::Null);

    assert_eq!(Thing::from_row(row).unwrap(), thing);
}

#[test]
fn from_row_rejects_wrong_column_count() {
    let err = Thing::from_row(vec![StoredValue::Null]).unwrap_err();
    assert!(matches!(
        err,
        bedrock::DecodeError::ColumnCount {
            expected: 4,
            found: 1,
            ..
        }
    ));
}

// serde names `r#type` "type", before any rename rule applies.
#[derive(Debug, Clone, PartialEq, Serialize, Collection)]
struct Tagged {
    #[bedrock(id)]
    id: i64,
    r#type: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Collection)]
#[serde(rename_all = "camelCase")]
struct CamelTagged {
    #[bedrock(id)]
    id: i64,
    r#type: String,
    raw_note: String,
}

fn serde_names(value: &impl Serialize) -> Vec<String> {
    let mut names: Vec<_> = serde_json::to_value(value)
        .unwrap()
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    names.sort_unstable();
    names
}

#[test]
fn a_raw_identifier_field_is_named_as_serde_names_it() {
    let tagged = Tagged {
        id: 1,
        r#type: "a".into(),
    };
    let spec = Tagged::spec();
    let mut columns: Vec<_> = spec.columns().map(|f| f.name.clone()).collect();
    columns.sort_unstable();
    assert_eq!(columns, ["id", "type"]);
    assert_eq!(columns, serde_names(&tagged));

    let camel = CamelTagged {
        id: 1,
        r#type: "a".into(),
        raw_note: "n".into(),
    };
    let spec = CamelTagged::spec();
    let mut columns: Vec<_> = spec.columns().map(|f| f.name.clone()).collect();
    columns.sort_unstable();
    assert_eq!(columns, ["id", "rawNote", "type"]);
    assert_eq!(columns, serde_names(&camel));
}
