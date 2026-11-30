"""Exact bounded Q-S03 RTT arithmetic and the revision-2 numeric codec.

This is a synthetic fixture profile, not physical precision or sample authority.
The two REAL fields each round an exact rational once, nearest with even ties.
Admission recovers integer sums and checks necessary numeric shape; it cannot
establish that a supplied row describes any actual observations.
"""

from __future__ import annotations

from fractions import Fraction
import math
from typing import Final


_VALID_LIMIT: Final[int] = 184
_SPAN_LIMIT_NS: Final[int] = 1_649
_I64_MAX: Final[int] = (1 << 63) - 1
_M2_LIMIT_NS2: Final[int] = 125_083_246  # 184 * 1649**2 / 4.
_MEAN_ERROR_NS: Final[Fraction] = Fraction(1, 1 << 43)
_M2_ERROR_NS2: Final[Fraction] = Fraction(1, 1 << 27)


def _rounded(value: Fraction) -> float:
    """Round one bounded exact rational; canonicalize exact/rounded zero."""
    if type(value) is not Fraction or not 0 <= value <= _M2_LIMIT_NS2:
        raise ValueError("general-codec-range")
    result: float = float(value)
    if not math.isfinite(result):
        raise ValueError("general-codec-nonfinite")
    return 0.0 if result == 0.0 else result


def _real(value: object, maximum: int) -> float:
    """Admit a finite, nonnegative canonical binary64 field before arithmetic."""
    if (type(value) is not float or not math.isfinite(value)
            or not 0.0 <= value <= maximum
            or (value == 0.0 and math.copysign(1.0, value) < 0.0)):
        raise ValueError("general-real-type-range-or-zero")
    return value


def _admit(count: int, minimum: int, maximum: int, anchor: int,
           mean_delta: object, m2: object) -> None:
    """Check frozen revision-2 codec and necessary extrema/moment conditions.

    S recovery error is at most n*2^-43 < 1/2; Q recovery error is at most
    2^-27 < 1/2. Canonical re-encoding checks the original field bits (positive
    zero was checked separately). This establishes numeric shape, not lineage.
    """
    if (type(count) is not int or not 1 <= count <= _VALID_LIMIT
            or type(minimum) is not int or type(maximum) is not int
            or type(anchor) is not int
            or not 0 <= minimum <= maximum <= _I64_MAX or anchor != minimum):
        raise ValueError("general-count-or-endpoint")
    span: int = maximum - minimum
    if span > _SPAN_LIMIT_NS:
        raise ValueError("general-span")
    mean: float = _real(mean_delta, _SPAN_LIMIT_NS)
    moment: float = _real(m2, _M2_LIMIT_NS2)
    total: int = round(Fraction.from_float(mean) * count)
    squares: int = round(Fraction.from_float(moment) + Fraction(total * total, count))
    exact_mean: Fraction = Fraction(total, count)
    exact_m2: Fraction = Fraction(squares, 1) - Fraction(total * total, count)
    if (not 0 <= total <= count * span or total * total > count * squares
            or squares > span * total or (squares - total) % 2 != 0):
        raise ValueError("general-moment-shape")
    if span == 0:
        if total != 0 or squares != 0:
            raise ValueError("general-constant-shape")
    elif (count < 2 or not span <= total <= (count - 1) * span
          or squares < span * span
          or 2 * count * squares - 2 * total * total < count * span * span
          or (count == 2 and (total != span or squares != span * span))):
        raise ValueError("general-extrema-shape")
    if _rounded(exact_mean) != mean or _rounded(exact_m2) != moment:
        raise ValueError("general-noncanonical-codec")


def _moments(values: tuple[int, ...]) -> tuple[int, int, int, float, float]:
    """Compute all supported nonempty populations from exact integer endpoints.

    Work/scratch is bounded by 184 inputs; differences precede every conversion.
    Returning a pair (integer anchor, REAL delta) avoids loss above 2^53.
    """
    if type(values) is not tuple or not 1 <= len(values) <= _VALID_LIMIT:
        raise ValueError("general-value-bound")
    value: int
    for value in values:
        if type(value) is not int or not 0 <= value <= _I64_MAX:
            raise ValueError("general-value-type-or-range")
    minimum: int = min(values)
    maximum: int = max(values)
    if maximum - minimum > _SPAN_LIMIT_NS:
        raise ValueError("general-span")
    count: int = len(values)
    total: int = 0
    squares: int = 0
    for value in values:
        delta: int = value - minimum
        total += delta
        squares += delta * delta
    mean_delta: float = _rounded(Fraction(total, count))
    m2: float = _rounded(Fraction(squares, 1) - Fraction(total * total, count))
    _admit(count, minimum, maximum, minimum, mean_delta, m2)
    return minimum, maximum, minimum, mean_delta, m2
