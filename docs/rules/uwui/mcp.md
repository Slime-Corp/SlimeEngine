# `uwui-mcp`: a program given to an MCP client

Concerns: `crates/uwui-mcp`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

MCP, the Model Context Protocol, is the open protocol through which AI agents call the tools of other programs.
`uwui-mcp` is uwui's library for writing an MCP server: it turns an agent's call into requests of the
[agents' protocol](agent-protocol.md), and a program's answers into what the agent reads. The engine's server,
[`slime-mcp`](../engine/engine-tools.md), stands on it.

## A server on the library

- **The server's own type reaches the program.** It implements `Carrier`, which sends a request and cancels it, and does
  no more: the server chooses the program that each request goes to.
  ([ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md),
  [ADR-0272](../../adr/0272-the-carriers-families-and-its-connections-state-join-it-at-their-first-reader.md))
- **It depends on no crate of the engine's,** which adds its families in `slime-mcp`; and no application links it, since
  `rmcp`, the MCP library below it, is under Apache-2.0 alone. `scripts/check.sh` checks the first, and the second on
  *Hunna Wood*.
  ([ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md))
- **Tools come by families,** those of the protocol: a `Family` is its tools and its paragraph of the server's
  instructions. Tools that send no request are the server's own, and its paragraph comes first.
  ([ADR-0274](../../adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md))
- **A tool's name is given once.** A name already taken, even by a disabled tool, is an error that names both owners,
  and the server does not start. `rmcp` alone would replace the first tool without a word.
  ([ADR-0274](../../adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md))
- **The list of tools does not change** with what an agent asks: MCP forbids it. Finding the right tool is the work of
  the agent's client. Each family therefore keeps few tools, and all the actions that a program declares go through two,
  one that lists them and one that runs them.
  ([ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md),
  [ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))
- **The server keeps nothing for an agent between two calls:** MCP has no session. What the next call needs is a cursor
  or a handle, which the agent passes back.
  ([ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md))

## A call

- **A tool sends its family's own type** through `request`, which writes it and reads the reply through the core. No
  method nor field is named by hand.
  ([ADR-0274](../../adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md))
- **A program's fault is a tool's error,** `isError`, whose text the model reads to correct itself. For a cursor that is
  `STALE`, it says to list again from the start. JSON-RPC's errors are for an unknown tool or a malformed call alone.
  ([ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md))
- **A family that the program does not serve** is refused by the carrier as it sends. No check comes before: the request
  could go to another program by then.
  ([ADR-0274](../../adr/0274-the-engines-families-typed-on-the-cores-way-a-family-not-served-refused-as-it-is-sent-m6d9a2b-cut-in-two.md))
- **A call that its client cancels** cancels the request in the program, and gives no answer, as MCP asks.
  ([ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md))
- **The agent's name and version** are those that its client gives, cut so that the [hello](agent-protocol.md) stays
  within its limit whatever their characters.
  ([ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md))

## Lists

- **One way to read a long list.** Each tool that reads one takes `cursor`, and writes `next` first, as a client may cut
  a long output. `gather` gathers the program's pages for it, their cursors passed on untouched. What it gives is small
  enough for a client to take whole (`PAGE_BYTES`).
  ([ADR-0260](../../adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md),
  [ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md))

## Waiting for a change

- **An agent follows what changes through tools that wait,** never events: its client gives the model what a tool
  returns, and no notification. What changes between two calls is seen at the next, from its handle.
  ([ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md))
- **A tool waits `MOST_WAIT` at most,** under the 60 seconds after which one client stops a call; a longer wait is cut
  to it. Past its bound, the request is cancelled through the protocol, never dropped, so that the program frees its
  place. `waited` does both. A test never waits that long.
  ([ADR-0308](../../adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md),
  [ADR-0310](../../adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md),
  [ADR-0314](../../adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md))
- **The handle goes both ways.** The next call takes it as an argument, and the result gives it on a line: `end`, a
  cursor at a list's end, or `after`, the [elements that a wait showed](agent-interface.md). A wait that nothing met
  gives back the one that it was given.
  ([ADR-0310](../../adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md),
  [ADR-0314](../../adr/0314-m6d9a2c4-cut-in-two-an-interfaces-wait-gives-the-elements-seen-as-after.md))

## Not built yet

- **A server of uwui's own, as a program,** at uwui's first stage. It will also start the application that it drives;
  until then, a person starts it and turns listening on.
  ([ADR-0269](../../adr/0269-uwuis-mcp-library-reaches-a-program-through-its-host-faults-as-tool-errors-changes-followed-by-requests-that-wait-m6d9a2-cut-in-three.md),
  [ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md))

## See also

- [What agents see of an interface, and wait for](agent-interface.md)
- [Who lets an agent in](agent-rights.md)
