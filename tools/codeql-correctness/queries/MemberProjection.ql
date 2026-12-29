// SPDX-License-Identifier: GPL-2.0-only
/** Inventory extracted Engine and Core files independently of findings. Counts include in-tree tests. */

import rust

from File file, string path, int bodies, int counts
where
  path = file.getRelativePath() and
  path.matches(["crates/nevrotick-engine/src/%.rs", "crates/time-core/src/%.rs"]) and
  bodies = count(Function f | f.getLocation().getFile() = file and f.hasBody()) and
  counts =
    count(MethodCallExpr call |
      call.getLocation().getFile() = file and
      call.getIdentifier().getText() = ["as_secs", "as_millis", "as_micros", "as_nanos"] and
      call.getArgList().getNumberOfArgs() = 0
    )
select "member-file", path, 1, 1, bodies.toString(), counts.toString()
