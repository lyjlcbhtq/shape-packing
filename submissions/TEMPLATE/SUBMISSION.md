---
spec: submission.md/v1
problem: ../../PROBLEM.md
title: 21_L_in_5 multi-start L-BFGS + SAT improvement
author: your-github-handle
date: 2026-12-12
results:
  - track: non-convex
    value: 6.894012345678
    notes: "21_L_in_5 (previous best 7.18193), exact-rational verified"
agent:
  model: null
  harness: null
  role: assisted
code: ./
problem_id: 21_L_in_5
discoverer: your-github-handle
refiner: null
solver: custom-lbfgs-sa
verification_tier: exact-rational
coordinates_file: solution.json
---

# Submission: 21_L_in_5

## Verification Output

```text
python scripts/verify_exact.py submissions/TEMPLATE/solution.json
[EXACT-RATIONAL] mp60=True rational=True metric=6.894012345678
```

## Method & Notes

- Describe the initialization, optimization method, and refinement schedule used.
- Note any dead ends or symmetry properties worth logging in `notes/README.md`.
