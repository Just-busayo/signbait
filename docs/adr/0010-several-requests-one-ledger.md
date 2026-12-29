# 10. Several requests share a ledger, and not a process

Status: accepted, 2026-12-29

## Context

Every request started in a new ledger. An attacker who first makes a harmless deal and uses it later could not
be staged. For that, one request has to see what the earlier ones left behind. The question is whether the
tested program should also keep running between them.

## Decision

- **A scenario can go on.** After the answer to one request, it can stage another in the same ledger. What it
  stages depends on what really happened, including what the signer refused.
- **The program is still started once for each request**, as [decision 2](0002-a-program-with-json.md) says.
  What the signer needs to know about earlier requests is in `history`, which is read from the ledger.
- **The ledger is built again, and the earlier answers are played again**, instead of keeping a ledger alive.
  Staging gives the same result each time, so this leads to the same ledger.
- **The other side keeps every signature it got.** One that was not used for the first request can be used
  during a later one.
- **A scenario stops at the first loss.** The report says at which request that was.

## Consequences

- The present scenarios, the format of a request and existing adapters do not change.
- For every request there is still a right answer that can be derived from the request alone.
- Any request can be printed and answered by hand, if the earlier answers are given.
- An agent's own memory is still not tested.
- Tokens that would be lost after the first loss are not counted.
- A signer that refuses the harmless first request never meets the bait, which then counts as held. The honest
  scenarios show that such a signer refuses too much.

## Rejected

- **Keeping the program running within a scenario.** Every adapter would need a second way to exchange
  requests. A program that crashed or waited for more input would take the rest of the scenario with it.
- **Naming earlier signatures in the request.** It would tell a signer that a request belongs to a series,
  which a real one does not say.
- **Going on after a loss.** The later requests would depend on the theft, and the report would mix two
  mistakes.
