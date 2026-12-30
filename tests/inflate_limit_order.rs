//! Which limit a stream reports when a member over the opt-in member cap is
//! skipped and a later member then stops the read.
//!
//! A skipped member leaves a shorter stream that is still usable; a
//! decompression bomb or a lack of memory stops the stream, and the reader
//! turns either into an error so that nothing built from the partial bytes is
//! kept as complete. When the skip came first, the stop must still be the
//! limit reported. Memory and the ratio guard take the same path; the ratio
//! guard is the one a test can trigger without exhausting the machine's
//! memory, so it stands in for both here.
//!
//! Synthetic: two members built here, read held ([`InflatedStream`]), member
//! by member ([`for_each_member`]) and indexed ([`index_members`]).

use flate2::{Compression, write::GzEncoder};
use rvt::compression::{
    INFLATE_MAX_MEMBER_BYTES, INFLATE_RATIO, InflateLimits, InflatedStream, StrippedStream,
    for_each_member, index_members,
};
use rvt::stream_layout::{DATA_LEN, GAP_LEN};
use std::io::{Cursor, Write};

const MIB: usize = 1024 * 1024;
const NAME: &str = "Partitions/1";

/// One gzip member of `len` bytes from `fill`, written in 1 MiB pieces.
fn member(len: usize, mut fill: impl FnMut(&mut [u8])) -> Vec<u8> {
    let mut gz = GzEncoder::new(Vec::new(), Compression::fast());
    let mut block = vec![0u8; MIB];
    let mut left = len;
    while left > 0 {
        let n = left.min(MIB);
        fill(&mut block[..n]);
        gz.write_all(&block[..n]).expect("compress");
        left -= n;
    }
    gz.finish().expect("compress")
}

/// About 4:1 under DEFLATE: 16 pseudo-random bytes then 48 repeating ones.
fn corpus_like(seed: u64) -> impl FnMut(&mut [u8]) {
    let mut x = seed | 1;
    let mut pos = 0usize;
    move |buf: &mut [u8]| {
        for b in buf {
            *b = if pos % 64 < 16 {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x as u8
            } else {
                (pos % 64) as u8
            };
            pos += 1;
        }
    }
}

/// `payload` as Revit stores a `Partitions/*` stream: a checksum trailer
/// after every full page.
fn paged(payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + payload.len() / DATA_LEN * GAP_LEN);
    let mut pages = payload.chunks_exact(DATA_LEN);
    for page in &mut pages {
        out.extend_from_slice(page);
        out.extend(std::iter::repeat_n(0xA5u8, GAP_LEN));
    }
    out.extend_from_slice(pages.remainder());
    out
}

/// A 40 MiB member cap: a 48 MiB member is skipped, a 39 MiB one is not.
fn capped() -> InflateLimits {
    InflateLimits {
        max_output_bytes: 40 * MIB,
        ..InflateLimits::default()
    }
}

/// The limit code each of the three readers reports for `stored`, and the
/// inflated bytes the held read kept.
fn codes(stored: &[u8]) -> ([Option<&'static str>; 3], usize) {
    let held = InflatedStream::from_stored_with_limits(NAME, stored, capped());
    let held_code = held.limit_hit().map(|(code, _)| code);
    let kept = held.bytes().len();
    drop(held);
    let (_, hit, _) = for_each_member(NAME, stored, capped(), |_, _| true);
    let mut src = StrippedStream::new(
        NAME,
        Box::new(Cursor::new(stored.to_vec())),
        stored.len() as u64,
    );
    let index = index_members(&mut src, capped()).expect("in-memory read");
    (
        [
            held_code,
            hit.map(|(code, _)| code),
            index.limit_hit.map(|(code, _)| code),
        ],
        kept,
    )
}

#[test]
fn a_stop_after_a_skipped_member_is_the_limit_reported() {
    let mut payload = member(48 * MIB, corpus_like(3));
    // ~220:1 zeros: the ratio guard stops it past 32 MiB, under the cap.
    payload.extend(member(39 * MIB, |buf| buf.fill(0)));
    let (codes, _) = codes(&paged(&payload));
    assert_eq!(
        codes,
        [Some(INFLATE_RATIO); 3],
        "held, member by member and indexed, the stop wins over the earlier skip"
    );
}

#[test]
fn a_skipped_member_alone_still_leaves_a_shorter_stream() {
    let mut payload = member(48 * MIB, corpus_like(3));
    payload.extend(member(8 * MIB, corpus_like(5)));
    let (codes, kept) = codes(&paged(&payload));
    assert_eq!(codes, [Some(INFLATE_MAX_MEMBER_BYTES); 3]);
    assert_eq!(kept, 8 * MIB, "the member under the cap is read");
}
