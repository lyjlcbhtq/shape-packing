import json
import math
import sqlite3
from decimal import Decimal
from pathlib import Path

import pytest

from scripts.verify_exact import (
    audit_database,
    mp_compute_friedman_metric,
    verify_exact_payload,
)


def _square_in_square_n1():
    # Unit square (side 1 -> circumradius 1/sqrt(2), rotated 45 deg -> axis-aligned)
    # In geometry.py, 4-gon has circumradius 1.0 (side sqrt(2)).
    # Rotated by pi/4, bounding box is [-1/sqrt(2), 1/sqrt(2)]^2, so S = 1.0.
    return {
        "N": 1,
        "inner_token": "4",
        "container_token": "4",
        "S": 1.0,
        "final_metric": 1.0,
        "values": [0.0, 0.0, 0.0],
    }


def test_verify_exact_passes_square_in_square():
    res = verify_exact_payload(_square_in_square_n1())
    assert res.valid_mp60 is True
    assert res.valid_rational is True
    assert res.tier == "exact-rational"
    assert abs(res.calc_metric - 1.0) < 1e-12


def test_verify_exact_passes_4_in_L_with_2s_metric():
    # Two unit squares in L-tromino container of S=1.0 -> Friedman metric s = 2.0 * S = 2.0
    # Wait: 4-gon in geometry.py has side sqrt(2); for 4_in_L, i_scale = sqrt(2), c_metric = 2*S -> metric = 2/sqrt(2) = sqrt(2).
    s_val = 1.0
    metric = float(mp_compute_friedman_metric(Decimal("1.0"), "4", "L"))
    # Place 1 square centered in bottom-left [-5/6, 1/6]^2 -> center (-1/3, -1/3), rotated pi/4 (half-width 1/sqrt(2) ~ 0.707 > 0.5, so scale S=2.0)
    s_val = 2.0
    metric = float(mp_compute_friedman_metric(Decimal("2.0"), "4", "L"))
    payload = {
        "N": 1,
        "inner_token": "4",
        "container_token": "L",
        "S": s_val,
        "final_metric": metric,
        "values": [-2.0 / 3.0, -2.0 / 3.0, math.pi / 4.0],
    }
    res = verify_exact_payload(payload)
    assert res.valid_mp60 is True
    assert res.valid_rational is True
    assert res.tier == "exact-rational"


def test_verify_exact_passes_curved_containers():
    # 1 unit circle in SEMICIRCLE of radius S=2.0: center at (0, 1.0)
    semi = {
        "N": 1,
        "inner_token": "CIRCLE",
        "container_token": "SEMICIRCLE",
        "S": 2.0,
        "final_metric": 2.0,
        "values": [0.0, 1.0, 0.0],
    }
    res_semi = verify_exact_payload(semi)
    assert res_semi.valid_mp60 is True
    assert res_semi.valid_rational is True

    # 1 unit circle in QUADRANT of radius S=2.5: center at (1.0, 1.0), hypot=sqrt(2) <= 1.5
    quad = {
        "N": 1,
        "inner_token": "CIRCLE",
        "container_token": "QUADRANT",
        "S": 2.5,
        "final_metric": 2.5,
        "values": [1.0, 1.0, 0.0],
    }
    res_quad = verify_exact_payload(quad)
    assert res_quad.valid_mp60 is True
    assert res_quad.valid_rational is True


def test_verify_exact_rejects_1e8_overlap():
    # Two circles separated by 2.0 - 1e-8 (passes float 1e-7, must FAIL 1e-12)
    payload = {
        "N": 2,
        "inner_token": "CIRCLE",
        "container_token": "CIRCLE",
        "S": 5.0,
        "final_metric": 5.0,
        "values": [0.0, 0.0, 0.0, 2.0 - 1e-8, 0.0, 0.0],
    }
    res = verify_exact_payload(payload)
    assert res.valid_mp60 is False
    assert res.tier == "invalid"
    assert any("overlap" in e.lower() for e in res.mp60_errors)


def test_verify_exact_rejects_concave_L_notch_intrusion():
    # L-shape inside L-container: placing piece in the cutout [1/6*S, 7/6*S]^2 must fail
    S = 3.0
    payload = {
        "N": 1,
        "inner_token": "L",
        "container_token": "L",
        "S": S,
        "final_metric": S,
        "values": [2.0, 2.0, 0.0],
    }
    res = verify_exact_payload(payload)
    assert res.valid_mp60 is False
    assert any("cutout" in e.lower() for e in res.mp60_errors)


def test_verify_exact_rejects_impossible_area_and_metric_mismatch():
    bad_area = {
        "N": 2,
        "inner_token": "CIRCLE",
        "container_token": "CIRCLE",
        "S": 1.1,
        "final_metric": 1.1,
        "values": [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    }
    res = verify_exact_payload(bad_area)
    assert res.valid_mp60 is False
    assert any("area" in e.lower() for e in res.mp60_errors)

    bad_metric = {
        "N": 1,
        "inner_token": "4",
        "container_token": "L",
        "S": 2.0,
        "final_metric": 1.0,  # Wrong (forgot 2*S / sqrt(2))
        "values": [-2.0 / 3.0, -2.0 / 3.0, math.pi / 4.0],
    }
    res_m = verify_exact_payload(bad_metric)
    assert res_m.valid_mp60 is False
    assert any("metric" in e.lower() for e in res_m.mp60_errors)


def test_audit_database_smoke(tmp_path: Path):
    db_file = tmp_path / "test.db"
    conn = sqlite3.connect(db_file)
    conn.execute(
        "CREATE TABLE problems (id TEXT PRIMARY KEY, inner_token TEXT, container_token TEXT, n INTEGER, best_s REAL, reference_s REAL)"
    )
    conn.execute(
        "CREATE TABLE solutions (id INTEGER PRIMARY KEY, problem_id TEXT, metric_s REAL, coordinates_json TEXT, is_current_record INTEGER)"
    )
    conn.execute(
        "INSERT INTO problems VALUES ('1_4_in_4', '4', '4', 1, 1.0, 1.1)"
    )
    conn.execute(
        "INSERT INTO solutions VALUES (1, '1_4_in_4', 1.0, ?, 1)",
        (json.dumps([0.0, 0.0, 0.0]),),
    )
    conn.commit()
    conn.close()

    report = audit_database(str(db_file), only_records=True)
    assert report["total"] == 1
    assert report["counts"]["exact-rational"] == 1
    assert report["counts"]["invalid"] == 0
