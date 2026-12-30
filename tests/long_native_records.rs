//! The value and object budget of one native record
//! (`native_document::DEFAULT_GRAPH_VALUES`): by default it grows with the
//! record, by one for each byte, from 100,000 up to 1,000,000. So a long
//! record is read whole, and a file made to exhaust the reader is refused
//! record by record, with the other records of its group still read.
//!
//! The files are built here: a schema of a few classes, the element index and
//! one partition with one group, in Revit 2023's framing.

use crate::stream_size_guards::paged;
use rvt::RevitFile;
use rvt::research::native_document::{self, DEFAULT_GRAPH_VALUES, Options, Record};
use std::io::Write;

const CAP: usize = 1_000_000;

// Field descriptors of `Formats/Latest`: the base type, then the container.
const BOOL: u32 = 1;
const INT: u32 = 4;
const UINT: u32 = 5;
const GUID: u32 = 9;
const INLINE: u32 = 14;
const NEW_POINTER: u32 = 0x020e;
const BYTE_ARRAY: u32 = 0x5002;
const INLINE_ARRAY: u32 = 0x500e;
const POINTER_ARRAY: u32 = 0x520e;

/// The schema's classes in tag order, the first being tag 12, each with its
/// fields: name, descriptor and the class an inline field names.
type Fields = &'static [(&'static str, u32, &'static str)];
const CLASSES: &[(&str, Fields)] = &[
    ("ContentMarker", &[]),
    ("ContentKey", &[]),
    ("SegmentMarker", &[]),
    ("SegmentCheckback", &[]),
    ("ElementId", &[("m_id", INT, "")]),
    ("EpisodeId", &[("m_id", INT, "")]),
    ("GuidValue", &[("m_guid", GUID, "")]),
    ("GuidHolder", &[("m_guid", INLINE, "GuidValue")]),
    ("Episode", &[("m_eGUID", INLINE, "GuidHolder")]),
    ("EpisodeList", &[("m_oEpisodes", INLINE_ARRAY, "Episode")]),
    (
        "DocumentHistory",
        &[("m_episodeList", INLINE, "EpisodeList")],
    ),
    (
        "ElementHistory",
        &[
            ("m_originalElementId", INLINE, "ElementId"),
            ("m_creationDate", INLINE, "EpisodeId"),
            ("m_lastModificationDate", INLINE, "EpisodeId"),
            ("m_lastUserModificationDate", INLINE, "EpisodeId"),
        ],
    ),
    (
        "ElemRec",
        &[
            ("m_id", INLINE, "ElementId"),
            ("m_history", INLINE, "ElementHistory"),
            ("m_OwningElementId", INLINE, "ElementId"),
            ("m_partitionId", INLINE, "ElementId"),
        ],
    ),
    ("IdentifierSource", &[]),
    (
        "ElemTable",
        &[
            ("m_elemArr", INLINE_ARRAY, "ElemRec"),
            ("m_graveyardRecs", INLINE_ARRAY, "ElementId"),
            ("m_pSource", NEW_POINTER, ""),
            ("m_bExpandAllOnLoad", BOOL, ""),
        ],
    ),
    (
        "IncrementVersion",
        &[
            ("m_causedByIncrementNumber", INT, ""),
            ("m_totalElements", UINT, ""),
        ],
    ),
    (
        "Increment",
        &[
            ("m_greatest", INLINE, "EpisodeId"),
            ("m_totalEpisodes", UINT, ""),
            ("m_totalElements", UINT, ""),
            ("m_incrementVersions", INLINE_ARRAY, "IncrementVersion"),
        ],
    ),
    (
        "DocumentIncrementTable",
        &[
            ("m_increments", INLINE_ARRAY, "Increment"),
            ("m_localIncrements", INLINE_ARRAY, "Increment"),
            ("m_permutation", INLINE_ARRAY, "IncrementVersion"),
        ],
    ),
    ("Empty", &[]),
    (
        "Bytes",
        &[("m_id", INLINE, "ElementId"), ("m_values", BYTE_ARRAY, "")],
    ),
    (
        "Empties",
        &[
            ("m_id", INLINE, "ElementId"),
            ("m_first", INLINE_ARRAY, "Empty"),
            ("m_second", INLINE_ARRAY, "Empty"),
        ],
    ),
    (
        "Pointers",
        &[
            ("m_id", INLINE, "ElementId"),
            ("m_objects", POINTER_ARRAY, ""),
        ],
    ),
    (
        "MaterialElem",
        &[
            ("m_id", INLINE, "ElementId"),
            ("m_pMaterial", NEW_POINTER, ""),
        ],
    ),
    ("Material", &[]),
];

fn tag(name: &str) -> u16 {
    let at = CLASSES.iter().position(|(class, _)| *class == name);
    12 + at.unwrap_or_else(|| panic!("no class {name}")) as u16
}

/// Little-endian bytes, appended field by field.
#[derive(Default)]
struct Bytes(Vec<u8>);

impl Bytes {
    fn u16(mut self, value: u16) -> Self {
        self.0.extend_from_slice(&value.to_le_bytes());
        self
    }
    fn u32(mut self, value: u32) -> Self {
        self.0.extend_from_slice(&value.to_le_bytes());
        self
    }
    fn raw(mut self, bytes: &[u8]) -> Self {
        self.0.extend_from_slice(bytes);
        self
    }
    fn name(self, name: &str, width: usize) -> Self {
        let length = (name.len() as u32).to_le_bytes();
        self.raw(&length[..width]).raw(name.as_bytes())
    }
}

fn schema() -> Vec<u8> {
    let mut out = Bytes::default();
    for (name, fields) in CLASSES {
        out = out.u16(0).name(name, 2).u16(0).u32(0);
        out = out.u32(fields.len() as u32);
        for (field, descriptor, class) in *fields {
            out = out.name(field, 4).u32(*descriptor);
            if !class.is_empty() {
                out = out.u16(tag(class));
            }
        }
        out = out.u32(0);
    }
    out.raw(&[0; 8]).0
}

/// `bytes` as one gzip member.
fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(bytes).expect("a Vec takes any write");
    encoder.finish().expect("a Vec takes any write")
}

/// A partition of one group, or of none where it holds no records.
fn partition(records: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut group = Bytes::default();
    for (id, body) in records {
        let length = body.len() as u32;
        group = group.u32(*id).u32(0).u32(length).raw(body).u32(length);
    }
    let mut out = Bytes::default().raw(&[0; 8]);
    if !records.is_empty() {
        let member = gzip(&group.0);
        out = out
            .u16(tag("SegmentMarker"))
            .u32(4)
            .u32(records.len() as u32)
            .u32(8 + member.len() as u32)
            .u32(records.iter().map(|(_, body)| body.len()).sum::<usize>() as u32)
            .raw(&102u64.to_le_bytes())
            .raw(&member);
    }
    out.u16(tag("ContentMarker")).u32(0).u32(u32::MAX).0
}

/// A Revit 2023 file whose elements 1, 2, ... have `bodies` as their records.
fn file(bodies: &[Vec<u8>]) -> Vec<u8> {
    let records = (1..).zip(bodies.iter().cloned()).collect();
    partitioned_file(&vec![0; bodies.len()], &[records])
}

/// A Revit 2023 file with `partitions` as its `Partitions/0`, `Partitions/1`,
/// ..., each the records it holds by element id. The current record of element
/// 1, 2, ... is in the partition `routes` gives, where that holds one.
pub(crate) fn partitioned_file(routes: &[u32], partitions: &[Vec<(u32, Vec<u8>)>]) -> Vec<u8> {
    let count = routes.len() as u32;
    let history = Bytes::default()
        .u16(tag("DocumentHistory"))
        .u32(0)
        .u32(1)
        .raw(&[7; 16])
        .u32(0);
    let mut index = Bytes::default().u16(tag("ElemTable")).u32(count);
    for (id, route) in (1..).zip(routes) {
        // The id, the original id, three episodes, no owner, no partition.
        // The second episode, the last change, routes to its partition.
        for value in [id, id, 0, *route, 0, u32::MAX, 0] {
            index = index.u32(value);
        }
    }
    let index = index
        .u32(0)
        .u32(u32::MAX)
        .u16(tag("IdentifierSource"))
        .raw(&[0])
        .u32(0);
    let mut increments = Bytes::default().u16(tag("DocumentIncrementTable"));
    for _ in ["global", "local"] {
        increments = increments.u32(partitions.len() as u32);
        // A row for each partition: its own episode as the greatest, the
        // episodes up to it, a count of elements, no versions.
        for episode in 0..partitions.len() as u32 {
            for value in [episode, episode + 1, count, 0] {
                increments = increments.u32(value);
            }
        }
    }
    let increments = increments.u32(0).u32(0);

    let info: Vec<u8> = "2023  20230101_0000(x64)"
        .encode_utf16()
        .flat_map(u16::to_le_bytes)
        .collect();
    let global = |bytes: Bytes| [vec![0; 8], gzip(&bytes.0)].concat();
    let mut cfb = cfb::CompoundFile::create(std::io::Cursor::new(Vec::new())).expect("create");
    for storage in ["/Formats", "/Global", "/Partitions"] {
        cfb.create_storage(storage).expect("create a storage");
    }
    for (path, bytes) in [
        ("/BasicFileInfo", info),
        ("/Formats/Latest", gzip(&schema())),
        ("/Global/History", global(history)),
        ("/Global/ElemTable", global(index)),
        ("/Global/DocumentIncrementTable", global(increments)),
    ]
    .into_iter()
    .map(|(path, bytes)| (path.to_string(), bytes))
    .chain(
        (0..)
            .zip(partitions)
            .map(|(number, records)| (format!("/Partitions/{number}"), paged(&partition(records)))),
    ) {
        let mut stream = cfb.create_stream(path).expect("create a stream");
        stream.write_all(&bytes).expect("write a stream");
    }
    cfb.flush().expect("flush");
    cfb.into_inner().into_inner()
}

fn record(class: &str, id: u32) -> Bytes {
    Bytes::default().u16(tag(class)).u32(id)
}

/// A record of `count` one-byte values, the last of them 9. Its graph holds
/// three values more: the id, the id's integer and the array.
fn bytes_record(id: u32, count: usize) -> Vec<u8> {
    let mut body = record("Bytes", id).u32(count as u32).raw(&vec![0; count]).0;
    *body.last_mut().expect("a body") = 9;
    body
}

/// A `MaterialElem` and its material, which has no fields here.
pub(crate) fn material_record(id: u32) -> Vec<u8> {
    let pointer = Bytes::default().u32(u32::MAX).u16(tag("Material")).0;
    record("MaterialElem", id).raw(&pointer).0
}

/// A record of `count` bytes that hardly compress.
pub(crate) fn noise_record(id: u32, count: usize) -> Vec<u8> {
    let mut state = 0x9e37_79b9_u32;
    let noise: Vec<u8> = (0..count)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state as u8
        })
        .collect();
    record("Bytes", id).u32(count as u32).raw(&noise).0
}

/// A record with two arrays of objects that have no fields, so no bytes.
fn empties_record(id: u32, first: u32, second: u32) -> Vec<u8> {
    record("Empties", id).u32(first).u32(second).0
}

/// A record of `count` pointers, each to an object of its own.
fn pointers_record(id: u32, count: usize) -> Vec<u8> {
    let pointer = Bytes::default().u32(u32::MAX).u16(tag("Empty")).0;
    record("Pointers", id)
        .u32(count as u32)
        .raw(&pointer.repeat(count))
        .0
}

fn read(bodies: &[Vec<u8>], options: &Options) -> (Vec<Record>, native_document::Summary) {
    let mut rf = RevitFile::open_bytes(file(bodies)).expect("open the built file");
    let mut records = Vec::new();
    let summary = native_document::extract_graphs(&mut rf, options, |record| {
        records.push(record);
        Ok(())
    })
    .expect("the group is framed, so its records are each read or refused");
    assert_eq!(records.len(), bodies.len(), "one record for each element");
    (records, summary)
}

#[track_caller]
fn assert_whole(record: &Record, count: usize) {
    assert_eq!(record.diagnostic, None);
    let graph = record.graph.as_ref().expect("a graph");
    assert_eq!(graph.consumed_bytes, record.source.body_bytes);
    let values = graph.objects[0].fields["m_values"]
        .as_array()
        .expect("the values");
    assert_eq!(values.len(), count);
    assert_eq!(values[count - 1].as_u64(), Some(9));
}

#[track_caller]
fn assert_refused(record: &Record, why: &str) {
    assert!(record.graph.is_none(), "a refused record has no graph");
    let diagnostic = record.diagnostic.as_deref().unwrap_or_default();
    assert!(diagnostic.contains(why), "{diagnostic:?} is not {why:?}");
}

#[test]
fn a_record_of_more_than_100_000_values_is_read_whole() {
    let most = CAP - 3;
    let (records, summary) = read(
        &[
            bytes_record(1, 10),
            bytes_record(2, 458_382),
            pointers_record(3, 150_000),
            bytes_record(4, most),
        ],
        &Options::default(),
    );
    assert_whole(&records[0], 10);
    assert_whole(&records[1], 458_382);
    assert_eq!(records[2].diagnostic, None);
    let graph = records[2].graph.as_ref().expect("a graph");
    assert_eq!((graph.objects.len(), graph.edges.len()), (150_001, 150_000));
    assert_whole(&records[3], most);
    assert_eq!(summary.complete_graph_records, 4);
    assert_eq!(summary.max_graph_values_observed, CAP);
    assert_eq!(summary.max_graph_objects_observed, 150_001);
}

/// Nine records, so the group is decoded on every core.
#[test]
fn a_record_past_its_budget_is_refused_and_the_others_are_read() {
    let half = DEFAULT_GRAPH_VALUES as u32 / 2;
    let mut lying = bytes_record(6, 200_000);
    lying[6..10].copy_from_slice(&u32::MAX.to_le_bytes());
    let (records, summary) = read(
        &[
            bytes_record(1, 200_000),
            // One value too many, and a longer array than any budget.
            bytes_record(2, CAP - 2),
            bytes_record(3, 3 * CAP),
            // 26 bytes or fewer that ask for more than 100,000 values.
            empties_record(4, half, half),
            empties_record(5, u32::MAX, 0),
            // A count that the record does not hold.
            lying,
            // More objects than a record may have.
            pointers_record(7, CAP + 1),
            empties_record(8, 5, 5),
            bytes_record(9, 200_000),
        ],
        &Options::default(),
    );
    assert_whole(&records[0], 200_000);
    assert_refused(&records[1], "value budget exceeded (1000000)");
    assert_refused(&records[2], "container count budget exceeded");
    assert_refused(&records[3], "value budget exceeded (100000)");
    assert_refused(&records[4], "container count budget exceeded");
    assert_refused(&records[5], "container count budget exceeded");
    assert_refused(&records[6], "container count budget exceeded");
    assert_eq!(records[7].diagnostic, None);
    assert_whole(&records[8], 200_000);
    assert_eq!(summary.unsupported_graph_records, 6);
    assert_eq!(summary.refused_graph_ids, [2, 3, 4, 5, 6, 7]);
}

#[test]
fn a_budget_other_than_the_default_is_kept() {
    let bodies = [
        bytes_record(1, 40_000),
        bytes_record(2, 60_000),
        bytes_record(3, 200_000),
    ];
    let values = Options {
        max_graph_values: 50_000,
        ..Options::default()
    };
    let (records, _) = read(&bodies, &values);
    assert_whole(&records[0], 40_000);
    assert_refused(&records[1], "value budget exceeded (50000)");
    assert_refused(&records[2], "container count budget exceeded");

    // The default written out is still the default, which grows; one less is a fixed limit.
    for (max_graph_values, whole) in [(DEFAULT_GRAPH_VALUES, true), (99_999, false)] {
        let options = Options {
            max_graph_values,
            ..Options::default()
        };
        let (records, _) = read(&[bytes_record(1, 200_000)], &options);
        assert_eq!(records[0].graph.is_some(), whole, "{max_graph_values}");
    }

    let objects = Options {
        max_graph_objects: 1_000,
        ..Options::default()
    };
    let (records, _) = read(
        &[pointers_record(1, 999), pointers_record(2, 1_000)],
        &objects,
    );
    assert_eq!(records[0].diagnostic, None);
    assert_refused(&records[1], "object budget exceeded");
}
