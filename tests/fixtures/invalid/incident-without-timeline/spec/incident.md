---
id: INC-001
title: "ArtifactStoreOutage"
type: incident
object: incident
---
<!-- incident authoring skeleton (spec-objects-operational). Contract
     (manifest body_extraction):
     - Frontmatter MUST carry id, title, type: incident, object: incident.
     - An incident is the module's one OBSERVED EXECUTION type, and the only
       one that carries an occurrence identity. Incident.json requires
       "## Properties" (H2, header exactly
       `Field | Type | Multiplicity | Constraints`) to hold at least one
       `identity` row (WHICH incident) and at least one `Timestamp` row
       (WHEN it was).
     - Incident is also the only type that declares `evidence`, the single
       canonical reference into the agent-ix/quoin#267 operational evidence
       record family. It references those records; it never copies a field
       of one.
     - "## Invariants" (H2): one `### <clauseId>` per clause, each owning one
       `ocl` fence.
     - "## Timeline" (H2) is REQUIRED; its body is extracted as `timeline`.
     - Timeline entries are timestamped (UTC), factual, and ordered. -->
# [INC-001] ArtifactStoreOutage

A bad configuration reload dropped artifact-store availability to 97.4% for
38 minutes, consuming most of the monthly error budget for SLO-001. Root
cause: `max_upload_size_mb` was set below the size of in-flight uploads,
turning resumed uploads into 500s.

## Properties

| Field | Type | Multiplicity | Constraints |
|---|---|---|---|
| incident_id | UUID | 1..1 | identity |
| detected_at | Timestamp | 1..1 | |
| resolved_at | Timestamp | 0..1 | |
| severity | String | 1..1 | enumValues: sev1\|sev2\|sev3 |
| breached_objective | ArtifactStoreAvailabilityObjective | 1..1 | |

## Invariants

The clauses the ArtifactStoreOutage declaration enforces. Each clause owns one
`ocl` fence under its own `### <clauseId>` heading; the fence text is carried
verbatim and never evaluated here.

### ResolutionFollowsDetection

```filament
present(self.resolved_at) implies self.resolved_at > self.detected_at
```

### SeverityOneBreachesAnObjective

```filament
self.severity = 'sev1' implies present(self.breached_objective)
```

