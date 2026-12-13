from pathlib import Path
import re


def _extract_frontmatter(path: Path) -> dict:
    text = path.read_text(encoding="utf-8")
    m = re.match(r"^---\n(.*?)\n---\n", text, re.DOTALL)
    assert m is not None, f"Missing YAML frontmatter in {path}"
    data = {}
    for line in m.group(1).splitlines():
        if not line.strip() or line.startswith(" ") or line.startswith("-"):
            continue
        if ":" in line:
            k, v = line.split(":", 1)
            data[k.strip()] = v.strip()
    return data


def test_problem_md_frontmatter_and_tracks():
    root = Path(__file__).resolve().parent.parent
    prob = root / "PROBLEM.md"
    assert prob.exists()
    fm = _extract_frontmatter(prob)
    assert fm.get("version") == "1"
    assert fm.get("id") == "targed-shape-packing"
    assert "GPL" in fm.get("license", "")
    text = prob.read_text(encoding="utf-8")
    assert "submissions/" in text
    assert "SUBMISSION.md" in text
    assert "scripts/verify_exact.py" in text
    for track in ("non-convex", "exotic-polygons", "circles-and-curved", "frontier-quads"):
        assert track in text


def test_submission_template_frontmatter():
    root = Path(__file__).resolve().parent.parent
    sub = root / "submissions" / "TEMPLATE" / "SUBMISSION.md"
    assert sub.exists()
    fm = _extract_frontmatter(sub)
    for key in ("problem_id", "track", "discoverer", "refiner", "solver", "ai_model", "metric_s", "verification_tier"):
        assert key in fm, f"Missing {key} in SUBMISSION.md template"
