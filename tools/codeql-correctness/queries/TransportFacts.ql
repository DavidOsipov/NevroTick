/** Keep pre/post and receive/transmit facts distinct. Age starts at the trailing return reading. */

import Roles

from Function f, Expr e, string name, string rule, string wanted, string got
where
  owner(f, "nevrotick-engine/src/lib.rs", "<nevrotick_engine::TransportFacts>::" + name) and
  (
    name = ["send_before", "send_after", "peer_receive_bits", "peer_transmit_bits"] and
    rule = "engine-" + name and
    accessor(f, e, wanted, got)
    or
    name = "receive_to_commit_age" and
    rule = "commit-age" and
    e = f.getBody().getTailExpr() and
    exists(Expr start, MethodCallExpr op |
      op = e and
      start = initializer(op.getPositionalArgument(0)) and
      wanted = "processing.checked_duration_since(read_return.mono_after)" and
      got =
        member(op.getReceiver()) + "." + method(op) + "(" + member(start.(FieldExpr).getContainer())
          + "." + member(start) + ")"
    )
  )
select rule, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
