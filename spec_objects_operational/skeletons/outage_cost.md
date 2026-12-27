---
id: OCG-001
title: "ExampleSystemOutageImpacts"
type: outage_cost
object: outage_cost
assessed_on: "2026-12-26"
relationships:
  - {type: assesses_outage_for, target: "ix://example-org/example-kb/AST-001"}
  - {type: assessed_by, target: "ix://example-org/example-kb/PRN-001"}
---
<!-- outage_cost authoring skeleton. Record the assessed system and assessor
     above, then one or more impact rows at each of the four horizons. Amount
     and Currency are both present for quantified money losses and both absent
     for other impacts. -->
# [OCG-001] ExampleSystemOutageImpacts

## Impacts

| Horizon | Kind | Loss | Amount | Currency |
|---|---|---|---|---|
| one_hour | financial | Example loss at one hour | 1200.00 | USD |
| four_hours | financial | Example loss at four hours | 4800.00 | USD |
| one_day | financial | Example loss at one day | 28800.00 | USD |
| one_week | financial | Example loss at one week | 201600.00 | USD |
