# The agents' protocol: messages, versions, requests, events, long lists

Concerns: `crates/uwui-agent`, `crates/uwui-agent-channel`

**A draft: [the ADRs rule](../README.md#pages-not-checked-yet), not this page.**

How an AI agent, or any other *tool*, asks a running *program*. The program's *host*, `uwui-desktop` or the engine,
answers. The *carrier* owns the connection. Both ends of the session are in `uwui-agent`, today's carrier in
`uwui-agent-channel`.

## One core

- **One protocol for every program.** A host that serves agents answers uwui's two *families* of messages,
  [`interface`](agent-interface.md) and [`actions`](../../adr/README.md#topics-without-a-page), and may add its own, as the engine does: never a second
  protocol. ([ADR-0218](../../adr/0218-one-core-for-agents-in-uwui.md),
  [ADR-0386](../../adr/0386-agents-list-and-run-the-declared-actions-by-a-family-of-their-own.md))
- **The session does no input nor output.** `uwui-agent` is given the bytes that came, and gives the messages to handle
  and the bytes to send. It opens no socket, starts no thread and reads no clock: a new carrier changes nothing in it.
  Whichever end connected, the program answers.
  ([ADR-0246](../../adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md))
- **A tool builds no interface:** `uwui-agent` holds the messages of uwui's families, and depends on no other crate of
  uwui's. ([ADR-0246](../../adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md),
  [ADR-0407](../../adr/0407-uwuis-crates-that-leave-and-their-names-one-crate-of-types-below-the-core.md))
- **An application on uwui asks for it,** by `uwui-desktop`'s feature `agents`, off by default: without it, it holds no
  channel.
  ([ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md))
- **The program's own thread neither writes to a connection nor waits on one:** the carrier's threads do. They sleep
  until something comes, without a timeout, then wake the program.
  ([ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md))

## Messages

- **JSON-RPC 2.0, one message a line.** A request has a number, a method, `family/name`, and parameters; its answer,
  that number, and a result or a *fault* with a code; an event is a notification. Bytes, as an image's pixels, follow
  their message at once: it says how many, and nothing comes between.
  ([ADR-0246](../../adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md))
- **A number that may pass 2^53 is written as text,** as JavaScript reads no larger integer exactly. A float that is not
  finite is refused, for now [where it is read](../../debt.md), as JSON's `null`: a family therefore has no optional
  float. ([ADR-0246](../../adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md))
- **The *hello* comes first.** The tool names the agent and itself, and gives
  [the secret that lets it in](agent-rights.md), its families, each at its version, and how large an answer it reads: a
  larger one becomes the fault `TOO_LARGE`. The program's *welcome* gives its name, the families served and refused, and
  its bounds. ([ADR-0246](../../adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md),
  [ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md))

## Versions

- **One for the core, one for each family.** Another version of the core refuses the connection. Another version of a
  family refuses that family alone, and gives the program's, so that the tool can say which side is older.
  ([ADR-0246](../../adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md),
  [ADR-0275](../../adr/0275-a-familys-refusal-gives-the-version-that-the-program-serves.md))
- **A version rises only when an older end would misread the change:** something removed or changed; a field added to a
  request, which an older program would ignore without a word; a new case of a choice in a reply or an event. A new
  message, a field added to a reply or an event, and a new case in a request, named by its tag or its constant, do not
  raise it. ([ADR-0278](../../adr/0278-families-versioned-by-major-and-minor-tools-speaking-several-majors.md),
  [ADR-0308](../../adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md),
  [M6d.9a2c1](https://github.com/Slime-Corp/SlimeEngine/blob/21a3c678541b01d74cd614354d939970b984b0a2/docs/stage-6d.md#m6d9a2c1--each-family-described))
- **A file beside the code describes each family's messages, and the core's:** `families/<family>.txt`,
  [written again](../../../CONTRIBUTING.md#making-a-change) in the change that touches them. A test fails when it is not
  current, or when the version should have risen since its kept copy, `<family>.<version>.txt`, which is never edited.
  ([ADR-0295](../../adr/0295-each-familys-messages-described-and-held-to-its-version-from-m6d9a2c.md),
  [ADR-0308](../../adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md))

## Requests

- **Begun in their order, answered in any order,** each when it is done. A tool that needs a request's effect before the
  next waits for its answer.
  ([ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md))
- **Each is answered once, cancelled or not.** A tool cancels one by the event `cancel`. One that has changed nothing
  yet is then never done, and answered `CANCELLED`; any other gives its result. A connection that closes cancels its
  own.
  ([ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md))
- **The welcome bounds the requests in flight on a connection, and their bytes.** The tool holds back what would pass
  that; the program answers it `BUSY`, the connection kept. A place frees before the tool can read any of its answer, or
  a tool within the bounds could be told `BUSY`.
  ([ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md),
  [ADR-0252](../../adr/0252-the-channels-bounds-of-memory-kept-by-its-carrier-until-a-second-one.md))
- **A tool that stops reading stops being served.** The carrier bounds the answers not yet written, of each connection
  and of all. It bounds the connections too: the next is refused, told why.
  ([ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md))
- **A busy agent holds up no frame.** At each turn, the host takes one request of each connection, then more while its
  budget of time lasts (`uwui_agent_channel::in_rounds`); the rest wait for the next, which it asks for. `uwui-desktop` takes
  the person's input first.
  ([ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md),
  [ADR-0336](../../adr/0336-m6d9a3a2c2b-the-persons-roots-drawn-apart-one-consent-for-both-hosts-in-the-looks-colors.md))
- **A request may wait for a change,** as `interface/wait`. At rest, it runs no frame and wakes no thread. A connection
  holds `MAX_WAITS` at most, of every family together, those cancelled left out, so that its other requests pass; one
  more that would have to wait is answered `BUSY`.
  ([ADR-0308](../../adr/0308-m6d9a2c-cut-in-four-each-familys-messages-described-in-lines-read-from-its-types-a-kept-copy-for-each-version.md),
  [ADR-0310](../../adr/0310-the-journals-wait-answered-once-the-simulation-ran-through-a-read-of-its-own-its-tool-gives-end.md),
  [ADR-0316](../../adr/0316-the-engine-holds-the-interfaces-waits-checked-where-its-presentation-frames-it.md))

## Events

- **The program declares each family's events,** and the welcome lists them. `subscribe` and `unsubscribe` name some;
  one name not declared, or of a family not served, refuses the whole request.
  ([ADR-0254](../../adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md))
- **An event tells a state.** Its current value comes after the answer to `subscribe`, then its changes; none comes
  after the answer to `unsubscribe`. A newer value replaces one not yet handed to the connection: a slow tool never
  grows the program's memory. The program builds none that no connection asked for.
  ([ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md),
  [ADR-0254](../../adr/0254-events-declared-in-the-welcome-replaced-in-the-carrier-published-at-the-frames-end.md))

## Long lists

- **A list that may be long is read by pages.** A request takes `cursor`, none for the start, and may ask a smaller
  page. The answer gives `next` while more may follow, never how much is left: counting would walk it all.
  ([ADR-0246](../../adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md),
  [ADR-0260](../../adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md))
- **A page is bounded in items, bytes and time,** but always moves on. It may come short, or empty: only the lack of
  `next` ends the list. The next one resumes without walking again what came before. An item there from the first page
  to the last is listed once, but for exceptions [among elements](agent-interface.md).
  ([ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md),
  [ADR-0260](../../adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md))
- **A cursor is an opaque text,** bound to the process, to what made it (a world, an interface, a journal), to its list
  and its filter. Once the process or the maker is another, it faults `STALE`: the tool starts again, on that code
  alone. One that does not read, or of another list or filter, faults `BAD_PARAMS`, as a bug.
  ([ADR-0260](../../adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md))
- **Long texts are cut, and the item names the fields cut:** no item is larger than a page, so none stops a list.
  ([ADR-0260](../../adr/0260-a-long-list-read-by-pages-a-cursor-bound-to-its-maker-pages-bounded-by-time-m6d9a1b3b-cut-in-two.md))

## Not built yet

- **A major and a minor version,** at uwui's first stage, with the connection of `uwui dev`, its development tool. An
  addition raises the minor, any other change the major. An older end ignores what it does not know; a newer one reads
  what is left out as its default, and asks nothing beyond the program's minor. A program serves one major of each
  family; a tool may speak several.
  ([ADR-0278](../../adr/0278-families-versioned-by-major-and-minor-tools-speaking-several-majors.md))
- **More carriers,** the session unchanged: that one, Android's, and the web's, where a message's bytes are a binary
  frame of their own. With the second, the bounds of memory move into the core.
  ([ADR-0246](../../adr/0246-one-core-for-agents-cut-in-five-a-session-without-input-or-output.md),
  [ADR-0252](../../adr/0252-the-channels-bounds-of-memory-kept-by-its-carrier-until-a-second-one.md))
- **Events that must all arrive,** as the log's lines, with their first reader.
  ([ADR-0250](../../adr/0250-requests-in-flight-in-any-order-cancelled-with-an-answer-bounded-in-the-core-events-by-subscription.md))

## See also

- [`uwui-mcp`, the library of MCP servers](mcp.md)
- [The channel to a running game or editor](../engine/engine-channel.md)
