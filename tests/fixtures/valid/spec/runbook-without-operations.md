---
id: RUN-002
title: "RestoreCacheAvailability"
type: runbook
object: runbook
---
<!-- runbook authoring template (spec-objects-operational). Contract (manifest
     body_extraction):
     - Frontmatter MUST carry id, title, type: runbook, object: runbook.
     - A runbook declares ACTIONS, not data: Runbook.json forbids `fields`,
       so this template carries NO "## Properties" section.
     - "## Operations" (H2, REQUIRED by Runbook.json): at least one
       operation. One `### <name>` per operation, an optional
       `| Param | Type | Multiplicity | Constraints |` table, a `Returns:`
       line where the operation returns a value, and optional `Pre:`/`Post:`
       lines naming clause ids declared in this same artifact.
     - "## Invariants" (H2): one `### <clauseId>` per clause, each owning one
       `ocl` fence.
     - "## Steps" (H2) is REQUIRED; its body is extracted as `steps`. It is
       the human-facing ordered view of the operations above, which are the
       authority. -->
# [RUN-002] RestoreCacheAvailability

Use this runbook when ALR-001 pages for an availability burn against SLO-001.

## Invariants

The clauses the RestoreArtifactStoreAvailability declaration enforces. Each
clause owns one `ocl` fence under its own `### <clauseId>` heading; the fence
text is carried verbatim and never evaluated here.

### NoActionBeforeAcknowledgement

```filament
self.acknowledged = true
```

### PageResolvedOnlyAfterRecovery

```filament
self.recoveredMinutes >= 15
```

## Steps

1. Acknowledge the page and confirm the burn rate on the availability
   dashboard so a flapping probe is ruled out (`acknowledge_page`).
2. Check pod health: `kubectl get pods -n apps -l app=artifact-store`. Restart
   any pod stuck in `CrashLoopBackOff` with `kubectl delete pod <name> -n apps`
   (`restart_unhealthy_replicas`).
3. Compare error onset with the deploy history. If a release shipped within
   the last hour, roll it back: `helm rollback artifact-store -n apps`
   (`roll_back_release`).
4. If errors persist, inspect dependency health — PostgreSQL connections and
   object-storage latency — via `kubectl logs deploy/artifact-store -n apps`.
5. Once the success ratio recovers above target for 15 minutes, resolve the
   page and open an incident record (`resolve_page`; see INC-001 for the
   expected shape).
