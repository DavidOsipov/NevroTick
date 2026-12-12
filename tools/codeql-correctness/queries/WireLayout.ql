/** Preserve fixed-header offsets, order and byte significance at each timestamp reader. */

import Roles

private predicate layout(string name, string bytes) {
  name = "seconds" and bytes = "0,1,2,3"
  or
  name = "fraction" and bytes = "4,5,6,7"
  or
  name = "root_delay_bits" and bytes = "4,5,6,7"
  or
  name = "root_dispersion_bits" and bytes = "8,9,10,11"
  or
  name = "reference_id" and bytes = "12,13,14,15"
  or
  name = "reference_timestamp" and bytes = "16,17,18,19,20,21,22,23"
  or
  name = "origin_timestamp" and bytes = "24,25,26,27,28,29,30,31"
  or
  name = "receive_timestamp" and bytes = "32,33,34,35,36,37,38,39"
  or
  name = "transmit_timestamp" and bytes = "40,41,42,43,44,45,46,47"
}

private string slots(ArrayExpr a) {
  result =
    strictconcat(int i, IndexExpr slot |
      slot = a.getExpr(i) and
      member(slot.getBase()) = "bytes" and
      ident(slot.getBase().(FieldExpr).getContainer()) = "self"
    |
      slot.getIndex().(LiteralExpr).getTextValue(), "," order by i
    )
}

from Function f, Expr e, string name, string wanted, string got, string kind
where
  (
    name = ["seconds", "fraction", "bits"] and kind = "NtpTimestamp"
    or
    not name = ["seconds", "fraction", "bits"] and kind = "RawHeader"
  ) and
  owner(f, "ntp-wire/src/header.rs", "<ntp_wire::header::" + kind + ">::" + name) and
  e = f.getBody().getTailExpr() and
  (
    name = "bits" and wanted = "from_be_bytes:bytes" and got = callee(e) + ":" + member(arg(e, 0))
    or
    exists(string bytes |
      layout(name, bytes) and
      (
        wanted = "from_be_bytes:" + bytes and got = callee(e) + ":" + slots(arg(e, 0))
        or
        wanted = bytes and got = slots(e.(StructExpr).getFieldExpr("bytes").getExpr())
      )
    )
  )
select "bytes-" + name, e.getLocation().getFile().getRelativePath(), e.getLocation().getStartLine(),
  e.getLocation().getStartColumn(), wanted, got
