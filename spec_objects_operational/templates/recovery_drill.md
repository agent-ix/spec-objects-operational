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
# start is the day the result holds from; end is the date the next test is due,
# no later than ended plus the target's test_interval_days.
validity_interval:
  start: 2026-12-01T04:30:00Z
  end: 2027-05-30
relationships:
  - {type: drills, target: "ix://example-org/example-kb/AST-001"}
  - {type: follows, target: "ix://example-org/example-kb/RUN-001"}
  - {type: restores_from, target: "ix://example-org/example-kb/BKP-001"}
  - {type: measured_against, target: "ix://example-org/example-kb/RTG-001"}
  - {type: performed_by, target: "ix://example-org/example-kb/PRN-001"}
---
<!-- recovery_drill authoring template (spec-objects-operational). Contract:
     - record_source is exercise, or imported for a signed restore result taken
       from elsewhere. started and ended are UTC with seconds. result is passed or failed.
       validity_interval.start is at or after ended; a date alone is its 00:00 UTC.
     - "## Steps": Step | Result (passed, failed, not-run) | Finished At (UTC,
       empty for a step that did not run). A passed drill has every step passed.
     - "## Corrective Actions": Action | Reference, required when failed. A
       passed drill lists here what it found, which shows its lessons.
     - "## Signature", if the drill is used as evidence: last in the file, one
       code block with an SSH signature of all that stands before the heading
       (`ssh-keygen -Y sign`, namespace quoin-recovery-drill:<system address>).
       Nothing may follow it. A changed record needs a new signature.
     - Frontmatter relationships: exactly one drills, follows, restores_from
       and measured_against, and
       at least one performed_by.
     - Optional restored_release_commit states the full lowercase SHA-1 or
       SHA-256 commit id of the released software restored; omit it when the
       drill does not identify one.
     - A failed drill is kept. A later drill is a new record. -->
# [DRL-001] OrderServiceRestoreDrill

The order service was restored from backup into the recovery sandbox.

## Steps

| Step | Result | Finished At |
|---|---|---|
| Provision an empty database | passed | 2026-12-01T02:40:00Z |
| Restore the latest snapshot | passed | 2026-12-01T03:55:00Z |
| Check order totals | passed | 2026-12-01T04:30:00Z |
