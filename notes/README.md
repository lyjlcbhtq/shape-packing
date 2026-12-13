# Per-Family Search Scratchpads (`notes/`)

Shared lightweight notes (modeled on `leaps-in-bounds`) so human optimizers and autonomous AI agents do not repeat plateaued initializations or dead-end solver schedules.

## Naming Convention

Create one Markdown file per shape family slug, e.g. `notes/l_in_5.md` or `notes/tan_in_4.md`.

## Recommended Template

```markdown
# Family: l_in_5 (L-Tromino in Regular Pentagon)

## Current Frontier
- Best logged: `N=21` (`s = 6.89401+`, `exact-rational`)

## What Worked
- Multi-start Rust L-BFGS + Adam shrink schedule with 2-rectangle SAT gradient.

## Plateaued / Dead Ends (Do Not Repeat)
- Naive random uniform restarts at `N >= 25` stall around ~4% above lower bound without soft-to-rigid or pinwheel seeding.
```
