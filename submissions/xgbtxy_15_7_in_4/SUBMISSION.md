---
spec: submission.md/v1
problem: ../../PROBLEM.md
title: Fifteen regular heptagons in a square with s = 8.411426722319
author: xgbtxy
date: 2026-12-13
results:
  - track: exotic-polygons
    value: 8.411426722319108
    notes: "15_7_in_4, previous archive value 8.42412108603244, exact-rational verified"
agent:
  model: OpenAI GPT-6
  harness: OpenAI Codex
  role: autonomous
ai_model: OpenAI GPT-6
ai_harness: OpenAI Codex
code: ./
problem_id: 15_7_in_4
discoverer: xgbtxy
refiner: null
solver: perimeter-triangle-slsqp
verification_tier: exact-rational
coordinates_file: solution.json
---

# Fifteen regular heptagons in a square

The square side drops from [8.42412108603244](https://targed.github.io/shape-packing/problem?id=15_7_in_4) to 8.411426722319108 in units of a heptagon side. The prior layout credited to targed in the [archive snapshot](https://github.com/targed/shape-packing/blob/1c303802203d39edc9a8432c79e02cf6cec236be/site/src/data/site_data.json) was used for comparison only. This is a feasible upper bound.

## Verification

```text
python scripts/verify_exact.py submissions/xgbtxy_15_7_in_4/solution.json
[EXACT-RATIONAL] mp60=True rational=True metric=8.411426722319
```

The repository SAT checker also accepted these coordinates. A separate GEOS check rebuilt the 15 polygons from the submitted numbers. All 105 pairs were disjoint and the square contained every polygon. The smallest pair and wall distances were approximately 1.80e-8 and 9.01e-9 in circumradius units.

## Construction

I used an axis-aligned square for the search and heptagons of circumradius one. Twelve initial centers lie on the perimeter of a 4 by 4 lattice with coordinates drawn from 0.93 times {-3, -1, 1, 3}. The remaining three form an equilateral triangle of circumradius 1.14 around the origin. Each start perturbs the centers and orientations.

For each pair, choose the edge of either polygon whose outward normal gives the largest separating gap. Keep the edge index fixed through a local solve, letting the normal turn with its polygon. Constrain every vertex of the other polygon to stay beyond the edge. Pairs with an initial gap of at least 0.75 can be omitted during that solve. Check all pairs again before keeping any candidate. Include every vertex against all four walls.

Minimize the square half-width with SLSQP using analytic derivatives, then choose fresh separating edges and repeat for up to five solves per start. Of 100 starts, the best was seed 54 after the fourth solve. For that seed, NumPy's default_rng first draws the triangle phase uniformly in [0, 2π/3), then independent normal offsets of standard deviation 0.055 in a 15 by 2 array, then 15 independent angles uniform in [−π/7, π/7). The perimeter order is increasing x, then increasing y. The triangle runs counterclockwise from the sampled phase.

Finally rotate the centers and orientations by π/4 to match the archive frame. Expand the centers and container by a factor of 1.00000001 while retaining unit heptagon circumradii. The published side is S sin(π/4) / sin(π/7). An additional 180 local perturbations yielded no further reduction.

OpenAI Codex performed the search, verification and write-up autonomously.
