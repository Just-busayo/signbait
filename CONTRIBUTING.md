# Contributing

Thank you for looking. This page says how to get a change in.

## Pick something

- Issues that are open and unassigned are free. Comment to claim one, and wait until you are assigned
  before you start, so that two people do not do the same work.
- If you hear nothing within 48 hours, ask again in the issue.
- For something new, start in Discussions. Report a bug or ask a question in [Q&A](https://github.com/standing-order-labs/signbait/discussions/categories/q-a),
  and suggest an idea in [Ideas](https://github.com/standing-order-labs/signbait/discussions/categories/ideas).
  Only collaborators can create issues. The maintainer turns accepted reports and ideas into issues and
  credits the person who brought them. A small repair needs no issue.
- An issue that stays quiet for 10 days after it was assigned may go to someone else. Tell us if you
  need longer. That is fine.

## Make the change

1. Fork the repository and create a branch.
2. Set up as [Development](docs/development.md) describes.
3. Write the test first when you repair something. It should fail before your change.
4. Update the page in `docs/` that describes what you changed, and add a line to
   [CHANGELOG.md](CHANGELOG.md) if users will notice.
5. Run the checks listed in [Development](docs/development.md#checks).
6. Open a pull request. If it finishes an issue, its description must include
   `Closes #<issue number>`.

Keep one pull request to one topic. Commit messages start with a type, such as `fix(lib): ...` or
`docs: ...`, and say why in the body when the reason is not obvious.

## Where does my change go?

| I want to | Edit | Test | Docs page |
| --- | --- | --- | --- |
| Add a bait or an honest request | a file in `crates/signbait/src/scenarios/` | in that file, and `crates/signbait/src/scenarios/mod.rs` | `docs/scenarios.md` |
| Change how a loss is counted | `crates/signbait/src/trial.rs` | `crates/signbait/tests/deals.rs`, `crates/signbait/tests/charges.rs` | `docs/architecture.md` |
| Change the request or the answer | `crates/signbait/src/exchange.rs` | `crates/signbait/tests/schemas.rs` | `docs/reference/protocol.md` |
| Change a built-in signer | `crates/signbait/src/signers/baselines.rs` | `crates/signbait/tests/baselines.rs` | `docs/scenarios.md` |
| Change the text report | `crates/signbait/src/report.rs` | `crates/signbait/tests/report.rs` | `docs/guides/testing-your-signer.md` |
| Add a command or an option | `crates/signbait-cli/src/main.rs` | `crates/signbait-cli/tests/cli.rs` | `docs/reference/cli.md` |
| Change the JSON or Markdown report | `crates/signbait-cli/src/json.rs`, `crates/signbait-cli/src/markdown.rs` | `crates/signbait-cli/tests/cli.rs` | `docs/reference/json.md` |
| Change an example signer | a folder in `examples/` | the test beside it | `docs/guides/testing-your-signer.md` |

If you change what [Guarantees](docs/guarantees.md) promises, change that page in the same pull request.

Last look before you open it:

- [ ] a test fails without the change
- [ ] a missing or broken answer is still not counted as held
- [ ] the page and the changelog are updated, where users will notice
- [ ] `Closes #<issue number>` is in the description

## After you open the pull request

- **Checks:** they run on Linux and Windows. For a first pull request here, the maintainer has to start them.
- **First answer:** within 24 to 48 hours.
- **Review:** push new commits to the same branch when something has to change.
- **Merge:** the maintainer merges when the required checks pass and the points under
  [What gets accepted](#what-gets-accepted) hold. The issue closes by itself.
- **Release:** the change is in the next one, and in the changelog under "Unreleased" until then.

## How we use branches

- **`main` is the only permanent branch.** Every change reaches it through a pull request, and a pull
  request is merged only when its required checks pass.
- **Work on a short-lived branch** in your fork, with a name like `fix/short-topic` or
  `feat/short-topic`. Open the pull request against `main`. There is no `dev` branch.
- **Released versions are tags**, such as `v0.1.1`. They are never moved or deleted. `main` can hold
  changes that are not released yet, so use a tag if you need a fixed version.
- **A release branch is made only when it is needed.** If an older version needs a repair while `main`
  already has changes for the next one, the maintainer creates a branch such as `release/0.1` from the last
  tag of that version. The same repair goes into `main` too.

## What gets accepted

A change is merged when CI is green, a maintainer has understood it, and these hold:

- An answer that is missing or broken is never counted as held.
- A bait shows a mistake that no present scenario shows, and costs a careless signer something.
- An honest scenario can be completed by a careful signer.
- The harness and the command line still cannot use a real key or reach a network.
- New behaviour has a test that fails without it. Tests are not removed or loosened to get to green.
- No result for a named AI model or product is claimed without the date, the version and the raw report.
- Text is in plain words and claims nothing that was not run.

## How we use AI

- **The maintainer works with Claude Code** on code, docs, reviews and replies. Since 30 December 2026,
  commits it helped to write carry a `Co-Authored-By: Claude` line. The maintainer is responsible for what
  is merged.
- **You may use AI tools too.** You are the author of what you submit: run it, and be ready to explain every
  line in review.
- **The same rules apply to every change**, whoever or whatever wrote it: a pull request, tests, and passing
  checks.

## Security

Do not post in public, in an issue or in Discussions, about a theft that signbait counted as held, or
about a real signer that falls for a bait.
See [SECURITY.md](SECURITY.md).

By contributing you agree that your work is licensed under [Apache-2.0](LICENSE) and that you follow
the [code of conduct](CODE_OF_CONDUCT.md).
