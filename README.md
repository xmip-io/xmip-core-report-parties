# xmip-core-report-parties

The Parties Report: the Parties a node recognizes, each with the
identities it is recognized by and presented with, and the Locations of
the node that take it or present it. A Report of
[xmip-core-report](https://github.com/xmip-io/xmip-core-report), a module
of its own as every Report is (ADR-0072, amendment 2026-12-09), one of
Xmip's own, which xmip-core-operate carries into the runtime's list
(`operate::reports`).

## What it reads

A Report of data that already exists, which the runtime reads itself:
nothing else presents it, so section 25 opens it as it opens a Quest's,
on a node's configuration or a cluster's `cluster.xmip` sliced for one
node, and changes nothing (ADR-0072, amendment 2026-12-09; `src/lib.rs`).
It reads at three levels:

1. **The node**, with a tally of its Parties by how it reaches each:
   *received from and sent to*, *received from*, *sent to*, *not used
   here*.
2. **Its Parties**, one row each, in the order `[[parties]]` gives them:
   the Party, how the node reaches it and its identities — each mechanism,
   what it is for and its value, and the secret Xmip presents by its name,
   never its value.
3. **One Party**, with its identifier, each Receive Location that takes it
   (`accept.party`), each Send Location that presents its `send`
   identities — named on the Location, its Send Port or its Send Port
   Group, as `configure::presenting::presents` reads it, the one reading a
   node starts by — and each identity behind it.

The Locations are the node's own and those the Applications it binds put
on it; where what it binds does not read, the Report is refused in the
words a node starting by it is refused in.

## Opening it

`xmip report Parties --configuration <path> [--node <node>] [--row
<party>]`, `Get-XmipReport -Name Parties -Configuration <path> [-Node
<node>] [-Row <party>]` and `/reports?report=Parties` open it.

## Tests

`src/tests.rs`, over the one installation a test composes
(`report::fixture::Composed`).
