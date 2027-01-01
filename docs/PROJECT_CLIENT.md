# Explicit private project acquisition

The project client is owned by Datasets and imports neither Server nor Cluster.
It acquires asserted private files through the separately authenticated private
store. Uploading private content does not publish it. Public catalogue acquisition
is unchanged when `server_url` is omitted.

```python
import nirs4all_datasets as datasets

materialized = datasets.get(
    "private_cohort",
    server_url="https://platform.example/nirs4all",
    token_file="/operator/private/datasets-reader.token",
    record_id="<64 lowercase hexadecimal owner record ID>",
    content_sha256="<same immutable owner envelope digest>",
    cache_dir="/operator/private/datasets-cache",
)
cohort = materialized.load()  # public nirs4all_io.Dataset; explicit declared profile only
```

`fetch(name, **kwargs)` uses the same acquisition. A platform root is extended by
the fixed `/api/datasets` mount. The lower-level constructor instead takes the
**complete owner mount**:

```python
from nirs4all_datasets.project_client import ProjectClient

client = ProjectClient(
    "https://platform.example/nirs4all/api/datasets",
    token_file="/operator/private/datasets-reader.token",
    timeout=30.0,
    # ca_file="/operator/trust/institutional-ca.pem",  # optional trust anchor
)
record = client.resolve("private_cohort", version="2.0.0")
materialized = client.materialize(
    record["record_id"], code="private_cohort",
    content_sha256=record["record_id"], cache_dir="/operator/private/datasets-cache",
)
```

HTTPS uses normal chain and hostname verification. `ca_file` provides a trust
anchor; it never disables verification. Literal-loopback HTTP is supported for
local qualification (`127.0.0.1`, `::1`); HTTP hostnames and remote HTTP refuse.
Mounted paths work. Userinfo, query, fragment, ambiguous path segments and encoded
base paths refuse. Environment proxies are disabled and every redirect refuses,
so credentials never follow an owner redirect. Errors contain fixed codes and
optional HTTP status, never reflected response bodies or credential values.
`timeout` is the socket-operation timeout, not an overall transfer deadline.

The credential order is explicit `token`, explicit `token_file`, then
`NIRS4ALL_PROJECT_TOKEN`. An empty or malformed explicit value refuses rather
than trying another source. Token files must be regular, single-link, owned by
the current user and have no group/other permissions; symlinks refuse. No
Dataverse environment/configuration or token is consulted. The existing
Dataverse path retains its own authority and precedence without `server_url`.

## Selection and integrity

`GET /v1/principal` requires `datasets.read` and returns verified `project_id`
and `principal_id`. It requires no Server or Cluster right. The client never
accepts a caller-selected project namespace.

`POST /v1/resolve` requires `datasets.read` and accepts JSON `{code, version?,
record_id?}`. The store searches committed project records directly, separately
from bounded `GET /v1/records` enumeration. It returns one complete committed
record, or `404 not_found` / `409 ambiguous_selection`. Every supplied selector
must agree. More than one committed content version requires an explicit
version or immutable record pin; the client never chooses the latest version.
The scan retains one candidate at a time and has linear metadata lookup cost;
it is not a large-store index or pagination qualification.

Datasets has two distinct identities here:

| Value | Meaning |
| --- | --- |
| `version` | Exact explicitly submitted `descriptor.versions.content`; existing descriptor validation uses its semantic version grammar. An omitted declaration remains absent and is never injected as `1.0.0` for selection. |
| `record_id` / `content_sha256` | SHA-256 of the owner's canonical submitted `{descriptor, files}` JSON envelope, including declared file hashes/sizes/order and excluding server stamps. `record_content_sha256(record)` exposes this owner algorithm. |

The client recomputes this immutable envelope identity, checks the verified
project/code/pins and downloads every declared file from that same record.
This digest is **not** an IO/DMD scientific dataset fingerprint and establishes
neither origin, rights nor numerical validity. A newly committed version cannot
replace a selection during transfer. Missing/denied/ambiguous requests never
try same-named catalogue, origin or local datasets.

When a file request receives HTTP 503 with the service's integer `Retry-After`
delay, the client waits and requests the same file from the pinned record.
Completed files stay in staging. Each file has a budget of 15 seconds of
requested delays and at most 15 retries. A delay exceeding the remaining budget,
an invalid or missing delay, and errors after the payload starts end the transfer.
The client never retries a submission.

All paths are confined to a private newly created staging directory. Every
file must match its full declared size and SHA-256 before directory publication
by atomic rename. Corruption or interruption removes staging and publishes no
partial dataset. Cache identity includes normalized complete service mount,
verified project and immutable record; cache hits still authorize and reverify
all declared files. Corrupt existing cache entries explicitly refuse and are
not silently repaired or replaced. Cache directories are operator-controlled;
symlink components, linked/nonregular files and public file permissions refuse.
Concurrent modification by the same local OS account is outside this cache
trust boundary. Process death can leave a private staging directory; no partial
directory is treated as a completed record. There is no range resume or staging
garbage collector in this profile.

## Materialized result and supported IO profile

`MaterializedDataset` exposes `name`/`code`, `directory: Path`, `project_id`,
`record_id`, `content_sha256`, and a copy-on-read `record` preserving the exact
descriptor/files/stamps. Its explicit `load()` returns `nirs4all_io.Dataset`.
Opaque/undeclared profiles are fully downloadable but `load()` refuses with
`unsupported_payload_profile`; absent IO refuses with `io_owner_unavailable`.

Declare the loader through descriptor fields accepted by the existing schema:

```json
{
  "reproducibility": {
    "payload_profile": "nirs4all.io.public-dataset-json.v1",
    "payload_path": "payload/cohort.json"
  }
}
```

The selected path must be one declared submitted file. Its JSON is the complete
IO public `nirs4all.dataset.v1` or `nirs4all.dataset.v2` envelope, constructed
through `nirs4all_io.Dataset.to_dict()`. Datasets only decodes JSON transport and
delegates to the actual installed `nirs4all_io.Dataset.from_dict()`; IO owns
schema/dtype/shape/mask/identity validation and alignment. This uses the public
native distribution's Python surface, never the private Python parity oracle.
The `.json` suffix is illustrative and never selects a loader.

The IO object retains per-source axes/units/coordinates and precision, source
presence masks, target masks/names/task, sample/group/independent-unit/repetition
identity, origins, fixed folds and deterministic partitions. Datasets never
invents missing metadata, fetches sources from the descriptor, executes submitted
code or adds a parser/scientific adapter. IO's v1/v2 finite portable transport
restrictions still apply; unsupported payloads explicitly refuse. A successful
load is not a promise that every SDK/native workflow accepts every IO dataset.
Dense workflow projections remain explicit owner operations and may refuse
masked/multisource/non-regression cohorts.

Cluster references can carry `{kind: "project", code, record_id,
content_sha256}`. Their owner mount and worker read credential are separately
provisioned host configuration, never fields of the job reference. Consumers
call the owner client and explicit `load()`; they must preserve that object's
scientific metadata and apply their own supported execution profile.

## Publication and evidence limits

The existing private store still refuses public-origin-download byte assertions,
origin fetching and mirroring before payload intake. This client adds no upload,
publication/promotion, card/qualification, origin detection or rights inference.
Private/anonymized descriptors do not become anonymous public payload services.
Public catalogue reads retain the existing origin/governance route; no new
anonymous public private-store byte endpoint is provided.

The implementation includes synthetic test sources in `tests/test_project_client.py`
for exact selection beyond bounded lists, version/pin/foreign rights, pre-body
denial, positive mounted TLS with a signed test CA, untrusted TLS refusal,
redirect/proxy policy, credentials, full hash/size, interrupted/corrupted bytes,
cache separation and actual public IO metadata preservation. These tests remain
**unexecuted at author completion** under the coordinated six-author source-only
gate. They are neither deployed evidence nor independent review. The TLS fixture
uses `openssl` at test time and skips if it is unavailable; owner-service cases
require installed Access, and the metadata case requires an IO artifact exposing
the public Dataset contract. Qualification must report those skips explicitly.
