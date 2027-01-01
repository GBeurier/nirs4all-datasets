# Hosted public Dataset payloads

The hosted public channel makes explicitly released publisher-supplied files
available anonymously. It is separate from catalog acquisition, external origin
links, metadata cards and the authenticated [project service](PROJECT_SERVICE.md).
This document describes authored interfaces; the installed-cohort acceptance
gate must pass before deployment or qualification is claimed.

## Retrieve an explicit public release

```python
from nirs4all_datasets import get_public, fetch_public

materialized = get_public(
    "publisher_dataset_code",
    server_url="https://your-existing-platform.example",
    version="1.0.0",
    cache_dir="/absolute/host-cache",
)
print(materialized.directory, materialized.publication_id, materialized.record_id)

# The alias fetch_public has the same anonymous materialization behavior.
# Loading is a separate, explicit operation, supported only for declared IO data.
cohort = materialized.load()
```

Supply an exact `record_id` or `content_sha256` to pin the public manifest
identity. A version may be omitted only when the owner can resolve it
unambiguously. The client refuses conflicting selectors and multiple active
versions rather than choosing a latest version. `PublicClient` can also address
the service base URL directly and `materialize(publication_id, ...)` selects an
exact active publication.

No token argument or credential lookup exists on this channel. It sends no
Authorization header or cookies, ignores proxy/netrc credentials and refuses
redirects. HTTPS is required except for literal loopback qualification. Public
file routes derive from the validated service URL and digest, never a descriptor
URL. Existing `get(..., server_url=...)` and `fetch(..., server_url=...)` remain
private and token-required; they do not fall back to public content.

Every exact listed file is downloaded, checked against its size and SHA-256, then
published atomically in a distinct `hosted-public` cache namespace partitioned by
service, publication and public record identity. A corrupt local cache refuses.
Private project caches remain separate even with a shared caller cache root.
Each new acquisition resolves active server state before reusing cached files;
a withdrawn publication cannot satisfy a new fetch. Downloaded copies remain
available to their holders after withdrawal.

`load()` delegates to the existing IO owner for
`reproducibility.payload_profile = "nirs4all.io.public-dataset-json.v1"` and the
exact declared `payload_path`. Unsupported profiles refuse. It does not infer
roles, targets or partitions from filenames or run a model. Other files remain
opaque. IO roundtrip preservation is a named operation, not scientific validation.

## Release from an existing private record

The offline store authenticates nobody. Hosts must verify the selected project,
destination rights and explicit consent before calling it. Source files must
already belong to a committed verified [PrivateStore](PRIVATE_STORE.md) record;
each must assert `byte_source = "user_provided"`. Unknown sources, mirrored
origins, metadata-only submissions and acquisition requests cannot enter this
public release path.

```python
from copy import deepcopy
from pathlib import Path
from nirs4all_datasets.private_store import PrivateStore, StoreContext
from nirs4all_datasets.public_store import PublicDatasetStore

# Identity comes from a trusted verified caller, never submitted JSON.
context = StoreContext("verified-project", "verified-principal")
source = PrivateStore(Path("/absolute/operator-state/dataset-content"))
public = PublicDatasetStore(Path("/absolute/operator-state/public-dataset-content"))
record = source.get_record(context, private_record_id)
release = deepcopy(record["descriptor"])
release["tier"] = "public"
release["governance"] = {
    "license": "CC0-1.0",  # Example only: choose rights that actually cover ALL files.
    "owner_steward": "Publisher",
    "redistribution_rights": "Publisher explicitly asserts the release rights",
    "consent_ethics_status": "Publisher declaration",
    "anonymization_status": "Publisher declaration",
    "permitted_use": "Publisher declaration",
    "access_policy": "Public anonymous downloads",
}
preview = public.preview(source, context, private_record_id, release)
# Review preview.descriptor, every file and all assertions before explicit consent.
result = public.publish(source, context, private_record_id, release, public_release=True)
```

The code assumes an existing `private_record_id`. Never assign a default open
license or infer release rights. The descriptor needs an explicit nonblank
`versions.content`. Only `tier` and `governance` may differ from the source raw
descriptor; all other declarations, including IO profile/path, axes, targets,
provenance and partitions, remain unchanged. Public tier must satisfy
`DatasetDescriptor.publication_blockers()`, including open license/origins and
release governance. This operation does not anonymize data. The private record
and its private-byte admission rule remain unchanged.

Preview creates no publication state. Consent must be exactly `True` before any
copy or write. The public store streams independent verified file copies to its
separate operator root, outside Git/catalog/cache; it never exposes the private
directory. It does not fetch or mirror catalog origin bytes. The public disk floor
is host policy, independent of the preserved private-store floor and intake
limits. No new intrinsic `.n4a` content-size or entry-count ceiling is introduced.

Global `(code, version)` is immutable across publishers and withdrawal. Identical
same-owner retries are idempotent; a conflicting owner or manifest returns 409.
Explicit identical re-release may reactivate the same publication ID.
`list_owned(context)` and `withdraw(context, publication_id)` are project-bound;
foreign and unknown IDs both return 404. Withdrawal is idempotent, stops future
anonymous reads and cannot recall previously downloaded bytes. There is no blob
garbage collection or arbitrary deletion API in this batch.

## Identity and assurance

The active DTO uses schema `nirs4all.datasets.hosted-public.v1`, a 32-hex
`publication_id`, the separate 64-hex public `record_id`, descriptor, exact file
manifest and fixed assurance. It contains no private project/principal/source
record IDs or filesystem paths. Public record identity is SHA-256 of canonical
JSON `{descriptor, files}` using sorted keys, compact separators, ASCII escaping
and finite values. The private envelope hash uses its own unchanged profile.

The public manifest SHA is **not** an IO scientific fingerprint. File integrity
does not prove origin, redistribution rights, anonymization or scientific safety.
Assurance remains `integrity=sha256`, `origin=publisher_asserted`,
`release_rights=publisher_asserted`, `scientific_validation=not_run`, including
after a successful IO load.

## Service and remaining limits

`public_service.create_public_app(store=...)` is a read-only ASGI service. Relative
routes are `GET /healthz`, `GET /records`, `GET /resolve`,
`GET /records/{publication_id}` and `GET|HEAD /records/{publication_id}/files/{sha256}`.
List pagination accepts limit 1..100 and opaque cursors. Resolve accepts `code`
plus optional exact `version`/`record_id`. Unknown/withdrawn resources return 404;
errors expose only safe codes. File replies use bounded streaming, octet-stream
attachment, exact content length and `Cache-Control: no-store`.
The `send_timeout` option defaults to 300 seconds for each response header or
body chunk. A download can run longer while the client continues accepting chunks.

Metadata reads validate manifest identity and metadata without rehashing every
payload. File opening verifies the selected anchored regular file before yield;
clients verify all received bytes. Operator-controlled POSIX storage follows
the private owner's no-follow/no-hardlink boundaries. Hostile concurrent local
writers, large-store performance, Windows and public TLS require separate
qualification. Withdrawal cannot interrupt or recall an already opened/downloaded
copy. Source tests and command recipes are not executed acceptance evidence.

See the host [PUBLIC_DATASETS.md](../../nirs4all-server/docs/PUBLIC_DATASETS.md)
for protected routes, portal controls and the installed-cohort gate.
