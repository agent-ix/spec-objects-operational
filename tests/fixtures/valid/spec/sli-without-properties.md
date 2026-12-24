---
id: SLI-002
title: "CacheHitRatio"
type: sli
object: sli
---
<!-- sli authoring template (spec-objects-operational). Fill the query with
     the real measurement. Contract (manifest body_extraction):
     - Frontmatter MUST carry id, title, type: sli, object: sli.
     - "## Properties" (H2): the typed measurement. Header exactly
       `Field | Type | Multiplicity | Constraints`. Sli.json requires at
       least one MEASURED field — a `Type` cell with a trailing bracketed
       unit, e.g. `Duration [ms]` or `Decimal(5,4) [1]` (quoin FR-071) — so
       the indicator references a typed measurement rather than describing
       one in prose. It declares NO accumulated observation: no sample, no
       series, no measured value. Those are reached through an incident's
       evidence, never through a key here.
     - "## Invariants" (H2): one `### <clauseId>` per clause, each owning one
       `ocl` fence.
     - "## Query" (H2, REQUIRED) MUST contain a fenced code block; its
       content is extracted as `query`.
     - State what counts as a good event so the ratio is unambiguous. -->
# [SLI-002] CacheHitRatio

Availability is the ratio of successful requests (any HTTP status outside the
5xx range) to total requests served by the artifact-store API, measured over a
5-minute rate window.

## Query

```
sum(rate(http_requests_total{job="artifact-store", code!~"5.."}[5m]))
/
sum(rate(http_requests_total{job="artifact-store"}[5m]))
```
