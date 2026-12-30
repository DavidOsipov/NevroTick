"""Calculate expected signed reference differences from four same-origin u64 offsets in ns."""
from fractions import Fraction
from math import nextafter, inf
import json, struct, sys

MAX = 2**64 - 1

def bits(f):
    return int.from_bytes(struct.pack(">d", f), "big")

def expected(a,b,c,d):
    if not all(0 <= x <= MAX for x in (a,b,c,d)):
        raise ValueError("Provide four unsigned 64-bit nanosecond offsets")
    if b < a or d < c:
        return {"refusal":"ReferenceOrder"}
    ticks = (a+b) - (c+d)
    seconds = Fraction(ticks, 2_000_000_000)
    f = float(seconds)
    error = abs(Fraction(f) - seconds)
    for neighbor in (nextafter(f,-inf), nextafter(f,inf)):
        distance = abs(Fraction(neighbor) - seconds)
        if error > distance or (error == distance and bits(f) % 2):
            raise ArithmeticError("Rounding disagreement")
    bound = Fraction(0)
    if error:
        x = abs(seconds)
        e = x.numerator.bit_length() - x.denominator.bit_length()
        if x < Fraction(2)**e:
            e -= 1
        bound = Fraction(2)**(e - 53)
    if error > bound:
        raise ArithmeticError("Outside the exact binade bound")
    return dict(half_ns_ticks=ticks, seconds=str(seconds), seconds_bits=f"0x{bits(f):016x}",
                bound_bits=f"0x{bits(bound):016x}", exact_roundoff=str(error))

def controls():
    # Fixed comparison values from Engine tests/private/relative.rs, not inputs to the calculation.
    cases = [
        ((11,11,10,10), 2, 0x3e112e0be826d695, 0x3ac0000000000000),
        ((10,10,11,11), -2, 0xbe112e0be826d695, 0x3ac0000000000000),
        ((10,11,10,10), 1, 0x3e012e0be826d695, 0x3ab0000000000000),
        ((10,10,10,11), -1, 0xbe012e0be826d695, 0x3ab0000000000000),
        ((10,11,10,11), 0, 0, 0),
        ((MAX,MAX,0,0), 2*MAX, 0x42112e0be826d695, 0x3ec0000000000000),
        ((MAX-1,MAX,MAX,MAX), -1, 0xbe012e0be826d695, 0x3ab0000000000000),
    ]
    for args, ticks, rounded, bound in cases:
        v = expected(*args)
        if (v["half_ns_ticks"], int(v["seconds_bits"],16), int(v["bound_bits"],16)) != (ticks, rounded, bound):
            raise ArithmeticError((args,v))
    for args,ticks in [((12,15,8,10),9), ((8,10,12,15),-9), ((12,15,12,15),0), ((10,9,8,10),None)]:
        v = expected(*args)
        if v.get("half_ns_ticks") != ticks or (ticks is None and v != {"refusal":"ReferenceOrder"}):
            raise ArithmeticError((args,v))
    print("PASS. Seven Rust vectors and four direction, equality and refusal controls.")

if __name__ == "__main__":
    if len(sys.argv) == 1:
        controls()
    elif len(sys.argv) == 5:
        print(json.dumps(expected(*(int(x) for x in sys.argv[1:])), indent=2))
    else:
        sys.exit("Usage: engine-qa oracle [row_send_ns row_read_ns anchor_send_ns anchor_read_ns]")
