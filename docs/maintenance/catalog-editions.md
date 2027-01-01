# Regenerating the catalog and reviewing historical qualifications

The Python catalog builder owns both indexes. Run these checks in the package
environment from the repository root. They use checked-in metadata, including
source manifests, without fetching or opening measurements.

```sh
python catalog/scripts/validate.py
python catalog/scripts/check_catalog.py
cargo run --locked --manifest-path scripts/native-catalog/Cargo.toml -- --check
```

The Python check compares the serialized indexes with a fresh build and
rejects stale rows. The native check compares the inventory, descriptor fields,
current and historical hashes, sample counts and totals before checking the
embedded browser contracts.

To regenerate both indexes, run `python -m nirs4all_datasets.cli catalog --root .`.
Use `python -m nirs4all_datasets.cli index --root .` for the download contract
alone or `python catalog/scripts/check_catalog.py --write` to replace only the
YAML before checking both files. After reviewing any index changes, regenerate
the browser contracts with `cargo run --locked --manifest-path scripts/native-catalog/Cargo.toml`
and repeat the checks. The [December assembly](december-2026.md) records a
one-time import against a frozen Git revision.

## What survives a review

Rows in `catalog/datasets.yaml` report the current descriptor's
`processing_hash` and `metadata_hash`. Ordinarily a mismatch with the
qualification marks a row stale. A reviewed row carries a separate
`qualification.status` of `reviewed_historical`, the original qualification
hashes, its protocol, analysis scope when recorded and the approved
`n_samples`. A null count stays unknown. The catalog does not copy old
profile scores, signal classifications, curated variable lists or content
hashes into that edition. A new processing hash also prevents the download
index from advertising the historical canonical files.

The [edition register](../../catalog/reviewed-editions.json) binds each
exception to one descriptor and one qualification. Its initial review
compares `304f17f9` with `2dd5a2d3`. Both historical descriptor hashes
match the card on 193 entries. Of these, 190 changed variable directives
and sometimes related annotations, two changed attribution or citations,
and one added the widths of two existing grapevine instruments. The
identifiers, alignment levels, source observation counts and content
versions were unchanged. The two additional `native-1` profiles use the
original 0.7 assembly hashes. Manitoba retains 60 plots and FTIR-Plastics
retains an unknown physical sample count. Neither card had a metadata hash.

## Reviewing another edition

1. Compare the earlier and proposed descriptors, the qualification card and
   any manifest. Establish that the observation grain, source population and
   sample identities still support the exact count. If that cannot be shown,
   keep the row stale until qualification from authorized inputs is complete.
2. Record the evidence and scope in the review. Bind only that ID in the
   register. Use `manifest.processing_hash` and `manifest.metadata_hash`
   on the current descriptor, copy the historical integrity values to
   `qualification_processing_hash` and `qualification_metadata_hash`, and
   retain the card's `alignment.n_samples`. The three file digests cover
   UTF-8 descriptor YAML, card JSON and manifest JSON with LF line endings.
   Record a missing manifest as null. A present manifest must agree with the
   historical processing hash.
3. Regenerate and review both indexes. Changes to any bound file or value
   invalidate that review. Remove the entry when a new qualification replaces
   the historical one. Never refresh the entire register during generation.

An edition review covers the sample count only. Target statistics, identity
verification, access rights and historical qualification results require
their own evidence.

## Target copy review on 1 January 2027

The two UCPH granule descriptors mark `api_concentration_design_percent`
as a copy of the response. QIB (`new_dec26_s0492`) does the same for `label`.
Only the variable role changed. The historical count remains 216 in each
granule edition and unknown in QIB. No archive was reprocessed for this review.

## Reading a card

`nirs4all_datasets.card(id)` and `n4a-datasets card <id>` include
`qualification.status` on spectral cards. A `current` card matches the selected
descriptor. A `reviewed_historical` card carries the original qualification
hashes and an `edition` binding to the reviewed descriptor, card, manifest and
sample count. Its statistics still describe the earlier edition.

The API keeps the card content when the status is `stale` or `unverified`.
`stale` indicates a failed freshness or edition check. `unverified` indicates
that the descriptor or an applicable bundled catalog row is unavailable.
Only a verified `reviewed_historical` card includes an `edition` binding.


## Provider terms review on 1 January 2027

Relative to `5ff3d59a`, 442 descriptors change only the tier from `private`
to `public_origin`. This public listing retains the provider's conditions.
The access route remains independent of rights to an assembled copy.
No content, identity, sample count, license or processing hash changed.

The display refresh updated the two tier fields on each JSON card and the
usage text in Markdown and Croissant. For 301 current qualifications it
also updated the display metadata hash. For 141 previously reviewed
historical qualifications it retained the original qualification hashes,
manifest and approved count. Each of those reviews was verified against
its prior descriptor and card before rebinding the descriptor digest,
current metadata hash and display card digest. The display summaries
were rebound only after comparing every other card field with the
previous Git revision. No scientific result was recomputed.
