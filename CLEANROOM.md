# Clean-room policy

rvt-open is a clean-room implementation of a reader for the Autodesk
Revit on-disk format. Every byte-level finding in the repo must be
derived from **public** sources and state the sources it rests on. This
document states the policy in enforceable terms so contributors and
auditors can verify.

## Accepted sources

Any of these are fine for contributors to use when adding new
findings or decoders:

1. **Public byte observations.** Opening a Revit file in a hex
   editor and documenting what the bytes look like. The file itself
   can come from anywhere — Autodesk's public sample library
   (phi-ag/rvt corpus), files the contributor created themselves,
   or files a user has explicitly authorized sharing. The
   observations are independent of any Autodesk source code.
2. **Publicly-shipped symbol tables.** `RevitAPI.dll` is distributed
   by Autodesk as part of the publicly-downloadable Revit SDK /
   NuGet package. Its **exported C++ symbol list** (names + mangled
   type signatures) is a legitimate public reference. We use it
   to cross-check that class names we extract from
   `Formats/Latest` match the names Autodesk's own library uses.
   This is the same basis researchers have used for openly-published
   RVT research since at least 2014.
3. **Previously-published reverse-engineering work.** Academic
   papers on Revit forensics and other openly published format
   research are public sources whose findings can be referenced.
   Contributors should cite the source in the PR description. A third
   party's capture of Revit API output is such work: it is cited and used
   to know where to look, a value lands only when bytes of files CI can
   fetch, with Revit's own export or saved geometry, confirm it, and a claim
   only the capture supports is recorded as reported, not measured.
4. **IFC / buildingSMART specifications.** Freely published by
   buildingSMART International. Fair to use for IFC export
   mapping decisions.
5. **Autodesk's open-source IFC exporter,
   [`revit-ifc`](https://github.com/Autodesk/revit-ifc)** (LGPL v2, as
   its README states), for **what Revit's own IFC export writes**: how
   it forms an identifier, which entity or relationship it writes for
   an element, which value it takes. It is an add-in on Revit's public
   API and documents the export, not the file format, so findings about
   the bytes of a Revit file still come from sources 1 to 3. Read it,
   never copy it: cite the file and class, describe the behaviour in
   your own words, and write the code from that description. Copying or
   translating its code would bring its licence into this Apache-2.0
   tree. Constants and short strings the exporter feeds an identifier
   (a sub-element index, a hash key's wording) may be reproduced where
   the same identifier needs them. Every such finding is checked
   against Revit's own export of a real model before it lands.

## Forbidden sources

Do not use these. Findings derived from them will be rejected at PR
review and, if merged accidentally, removed in a subsequent commit
with the originating contributor's history preserved.

1. **Autodesk SDK source code.** Revit SDK headers / samples
   beyond the publicly-documented API surface are off limits.
   Using `RevitAPI.dll`'s **symbol exports** is fine (§Accepted
   sources); reading its **disassembly** is not.
2. **Commercial Revit-reading SDK source.** The internals of
   commercial Revit-reading SDKs are commercial-licensed. Do not
   copy, paraphrase, or translate them.
3. **Leaked internal documentation.** Format specifications
   obtained through unauthorized means (breaches, disclosures,
   internal Autodesk documents not published on public channels)
   must not be used.
4. **NDA material.** If any contributor has signed an NDA with
   Autodesk, a commercial Revit-reading SDK vendor, or a related party that covers Revit internals,
   they cannot contribute findings that their NDA covers. They
   remain welcome to contribute to non-NDA-covered areas (tests,
   CI, docs, tooling that doesn't require NDA knowledge).
5. **Decompiled internals beyond public symbol exports.** IDA /
   Ghidra output from `RevitAPI.dll` is only permissible at the
   level of "what functions does it export and with what
   signatures" — the data that appears in the DLL's public export
   table. Reconstructed pseudocode of internal functions is not
   accepted.

## Contributor declaration

When opening a non-trivial PR that adds format-level findings, the
contributor confirms the following in the PR description:

> "The changes in this PR are based on [list of sources from
> §Accepted sources]. I have not used Autodesk SDK source, commercial
> Revit-reading SDK source, leaked internal documentation, NDA material, or
> decompiled internal Revit implementation code beyond public
> symbol exports, and I have not copied or translated code from
> revit-ifc."

A one-sentence equivalent is fine. The point is that the finding's
provenance is on record.

For routine PRs (docs, tests, refactors, tooling), this declaration
isn't required — it applies specifically to format-RE findings
(new `FieldType` variants, walker improvements, element decoder
additions).

## Handling suspicious contributions

If a reviewer has reason to believe a PR's findings come from a
forbidden source, the reviewer:

1. Asks the contributor privately (not in the public PR) to
   confirm the source. Respects that contributors may have
   legitimate NDA constraints preventing disclosure of specific
   details.
2. If source cannot be confirmed as an §Accepted one, the PR is
   declined and the finding does not land. The contributor is not
   blocked from future work on non-RE parts of the project.
3. If a finding later turns out to have come from a forbidden
   source after merging, the commit is reverted, the affected
   code paths are re-derived clean-room by a different
   contributor, and the project posts a correction note.
   The different contributor can be an AI model in a session of its
   own that is given neither the source nor the code it replaces and
   cannot reach them there, as long as what it was given and what it
   did are on record (adopted 2026-12-23).

## Correction notes

**2026-12-23: how rvt-open knows that streams are stored in pages.**
The code that left out the blocks between a long stream's data
(`compression::strip_revit_page_checksums`, its three page constants
and the functions that said which streams it applied to) came into
rvt-open with the code rvt-open was derived from. When that code was
first written, another project's analysis of a third-party library's
loader was cited for it, and the function had that project's name for
it. An analysis of a third-party library is not an accepted source, so
neither it nor code written with it at hand should have come in. It
was relied on for three things:

- the size of a page, 65,249 bytes of which the last 353 are not data;
- that a last, shorter page is kept whole;
- which streams are stored in pages.

`tools/re/stored_page_from_bytes.py` now derives them from the bytes of
public files: the size by trying millions of layouts blind, each checked
against the CRC32 and length that a gzip member stores of its own data,
and the paged streams by the same checksums. How a last, shorter page
ends is an observation of its bytes (the tool's `last` check of its
length and of the block after its data), not something the checksums
decide: a member whose trailer comes before that block verifies either
way.

The code is written again too. `src/stream_layout.rs` was written by a
separate contributor, an AI model in a session of its own, from the
stored streams of 15 public files and a brief that named no number. It
was given neither the old code nor its source, it could not read the
repository, and the record of its steps shows no use of the web. The
old code was public before then, so it can't be shown that the model
never met it in training; it says it did not recognise the layout. Its
brief was written by someone who had read the old code.

The old code is gone. The functions that say when to apply the layout
(`prepare_stream_for_inflate` and the `inflate_stream_*` functions)
stay. Releases 0.1.0 and 0.2.0 hold the old code.

Two streams, `Global/History` and `Global/PartitionTable`, are shorter
than a page in every file measured, so the rule does nothing to them
and nothing tests it there.

## Why this matters

- Trust with the Autodesk / buildingSMART ecosystem and commercial
  SDK vendors. A
  project that scrupulously respects IP boundaries is more
  credible and less likely to invite litigation threats.
- Downstream users can ship rvt-open in commercial products. The
  Apache-2.0 license and recorded clean-room provenance are meant to
  keep viral-license and IP-contamination risk low; no process can
  rule such risk out, which is why the legal posture below asks users
  with specific constraints to take their own advice. Reading
  revit-ifc for what the export writes, and never copying its code,
  is part of that discipline.
- Contributors who want to work on the project without signing an
  NDA get a clear path.

## Legal posture

rvt-open is intended as a clean-room interoperability implementation.
It does not use Autodesk or commercial Revit-reading SDK sources, leaked documentation, or
decompiled proprietary implementation code. **Users with specific
legal constraints should evaluate the project with their own
counsel.** This document describes process and discipline; it is
not legal advice.
