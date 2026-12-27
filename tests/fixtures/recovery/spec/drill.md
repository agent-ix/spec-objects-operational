---
id: DRL-001
title: "OrderServiceRestoreDrill"
type: recovery_drill
object: recovery_drill
record_source: exercise
environment: "recovery sandbox"
started: 2026-12-01T02:00:00Z
ended: 2026-12-01T04:30:00Z
result: passed
measured_downtime_minutes: 150
measured_data_loss_minutes: 10
restored_release_commit: "0123456789abcdef0123456789abcdef01234567"
# The interval is far longer than a real one so that this example stays in
# effect; the target's test_interval_days allows it.
validity_interval:
  start: 2026-12-01T04:30:00Z
  end: 2125-01-01
relationships:
  - {type: drills, target: "ix://example-org/example-kb/AST-001"}
  - {type: follows, target: "ix://example-org/example-kb/RUN-001"}
  - {type: restores_from, target: "ix://example-org/example-kb/BKP-001"}
  - {type: measured_against, target: "ix://example-org/example-kb/RTG-001"}
  - {type: performed_by, target: "ix://example-org/example-kb/PRN-001"}
---
<!-- recovery_drill authoring skeleton (spec-objects-operational). Contract:
     - record_source is exercise, or imported for a signed restore result taken
       from elsewhere. started and ended are UTC. result is passed or failed.
     - "## Steps": Step | Result (passed, failed, not-run) | Finished At (UTC,
       empty for a step that did not run). A passed drill has every step passed.
     - "## Corrective Actions": Action | Reference, required when failed.
     - Frontmatter relationships: exactly one drills, follows, restores_from
       and measured_against, and
       at least one performed_by.
     - A failed drill is kept. A later drill is a new record. -->
# [DRL-001] OrderServiceRestoreDrill

The order service was restored from backup into the recovery sandbox.

## Steps

| Step | Result | Finished At |
|---|---|---|
| Provision an empty database | passed | 2026-12-01T02:40:00Z |
| Restore the latest snapshot | passed | 2026-12-01T03:55:00Z |
| Check order totals | passed | 2026-12-01T04:30:00Z |
