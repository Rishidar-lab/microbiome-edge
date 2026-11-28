"""Synthetic aggregate-only demonstration; not original Study 2 code."""
from math import sqrt

def audit(a, b, c, d):
    """Rows: sites; columns: two dietary categories."""
    if any(type(x) is not int or x < 0 for x in (a, b, c, d)):
        raise ValueError("Counts must be nonnegative integers")
    n = a + b + c + d
    margins = (a + b) * (c + d) * (a + c) * (b + d)
    if not n or not margins:
        raise ValueError("All row and column totals must be positive")
    return {
        "n": n,
        "phi": (a*d - b*c) / sqrt(margins),
        "site_only_apparent_accuracy": (max(a,b) + max(c,d)) / n,
        "both_classes_at_each_site": min(a,b,c,d) > 0,
    }

if __name__ == "__main__":
    result = audit(10, 5, 0, 15)
    assert result["n"] == 30
    assert abs(result["site_only_apparent_accuracy"] - 25/30) < 1e-12
    assert not result["both_classes_at_each_site"]
    assert abs(audit(5,5,5,5)["phi"]) < 1e-12
    try:
        audit(0,0,5,5)
    except ValueError:
        pass
    else:
        raise AssertionError("Zero row must fail")
    print("Synthetic aggregate checks passed:", result)
