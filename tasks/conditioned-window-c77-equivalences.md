# C77 window and variance mutation review

[S1.2 execution record](s1.2-regression-readiness.md#c77-current-window-and-variance-review--15-december-2026)
owns the results, costs and remaining gaps for REQ-8, BND-1 and
CHECK-7/8/25/27. This is an ordinary source review for the GNU
host, stable Rust 1.100.0 and cargo-mutants 27.1.0. OD-10 keeps formal
verification after V1.

The independent reviewer `/root/c77_math` examined the five exact
replacements below on the 864-file product
`91378fce6268423606138a6d0b2e4bfdd2c9dc5a00ab7b722d924cbda211e77c`.
Each received the verdict `independently-justified-equivalent`.
Use only the full descriptors matching the reviewed source and diffs.
The private policy binds every function, span, replacement, genre,
name, package, file and this document. The first four sites shifted
twenty lines after C67. Its original ledger and the earlier N1b
review keep their separate scopes. Run every descriptor and require
a matching actual miss before applying any adjustment. Equivalence
earns zero catches.

| Input | SHA-256 |
| --- | --- |
| [Window](../crates/time-core/src/conditioned_window.rs) | `faa06375ddc625020f379404e4f6e1ea0f887915ebb7bd2e503fd529b4114345` |
| [Variance](../crates/time-core/src/window_variance.rs) | `caf7de1f54f431f530c76b95ce22dafe5c62655b1882250e572469c038779296` |
| [Rational seconds](../crates/time-domain/src/rational_seconds.rs) | `ada5d45ca44c0de73dec7c262a98c0c11239bb47da70fe87603243ba9f4ad6a1` |
| Window descriptors, 268 | `e5e18438fc8c359a7d8ae3b1bf0d10d23d1d84f28aadc8a153cf5da7d04b47cc` |
| Variance descriptors, 60 | `52772ddad983890efe62d844be94ecccddb74eccb0272bbff82a488add350c53` |

All five arguments concern values, order, typed errors and observable
effects at the changed operation. The differing branches have bounded
scalar cost and no independent allocation, callback, I/O, retained
state or resource release. Recheck on any change to these contracts,
arithmetic environment, guards, callees, observable diagnostics,
tool configuration, source, descriptor or product. No claim about
elapsed cycle counts or floating-point status flags.

## C77-CEILING

Window 908:18, `ceiling_exponent`, `<` to `<=`. Diff SHA-256 prefix
`3bf6ac0d`. Consider every u128 magnitude and NonZeroU64 denominator.
Zero magnitude returns before the comparison. Otherwise the larger
operand divided by the smaller gives a nonzero integer with floor
logarithm in 0 through 127. Only equality changes the branch,
including at the smallest and largest possible equal pair. The quotient
is one, a power of two, with no remainder. Adding zero to the floor
or negating it both return integer zero. No checked operation fails
and the other magnitudes execute identical instructions at this branch.

## C77-EXPONENT

Window 1034:44, `exact_scale`, bitwise OR to XOR. Diff prefix
`bb6f666f`. On the full f64 and i32 domains, rejection of unsupported
values, powers and checked exponent overflow occurs independently of
the changed expression. Positive zero bypasses it. The field mask
`0x7ff0_0000_0000_0000` clears bits 52 through 62 from the first
operand. The second operand is a checked exponent between 1 and 2046
shifted left 52 places. Its only possible set bits are in that cleared
field. Thus union and exclusive union yield identical bits for both
signs, every significand and both allowed exponent extremes. The
independently scaled value, bit comparison and error return agree.

## C77-BOUND

Window 1073:40, `valid_bound`, `>` to `>=`. Diff prefix
`b38a9522`. All binary64 encodings are admitted for inspection.
Positive zero returns true by its bits. Negative zero fails
`is_normal`, as do subnormal values, infinities and NaNs. Only
nonzero normal operands reach the comparison. It has the same
truth value on all of them, including the smallest positive normal.
The significand test is reached under the same condition.

## C77-REFERENCE

Window 1259:53, `row_deltas`, `<` to `<=`. Diff prefix
`03110245`. Consider any checked pair of rows and any index,
including distinct rows at equal half-tick coordinates. The widened
u128 conversion fits 65 bits. Only equal coordinates select a different
sign. Their absolute difference is zero. Denominator admission is
independent of the sign. For zero magnitude
[RoundedRationalSeconds::new](../crates/time-domain/src/rational_seconds.rs#L532)
forces the positive sign before rounding and publication. The
retained rational, rounded bits and bound are therefore identical,
including any indexed conversion error. The phase operation is
independent. No downstream scaling or row inspection can observe the
temporary sign.

## C77-THRESHOLD

Variance 373:26, `WindowVarianceDivisors::derive`, `>` to `>=`.
Diff prefix `4f3d1589`. Invalid counts, inputs, median arithmetic,
spread and threshold failures return first in both versions.
The only differing comparison is equality with the rounded finite
threshold, including when addition of positive precision rounds
back to the minimum. The extra branch subtracts equal finite
numbers and divides zero directly by a checked positive finite
spread. With gradual underflow this gives zero even for the smallest
positive subnormal spread. Adding one yields one and squaring it
yields one, exactly the initialized divisor. No finite-result check
can fail. Every other distance follows the same path. The full
ordered divisor array, original inputs, subsequent iterations and
later possible errors agree.
